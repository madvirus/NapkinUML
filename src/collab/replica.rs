//! One window's copy of a shared project: what the host has confirmed, and this window's own
//! ops the host has not sent back yet. The window shows the confirmed project with its own
//! unconfirmed ops on top, so edits appear at once and still end up in the host's order.

use super::ops::{apply_all, Op};
use super::proto::Batch;
use crate::model::Project;
use std::collections::VecDeque;

/// What the window must do to the project it shows after a batch from the host.
#[derive(Debug)]
pub enum Update {
    /// Nothing: the batch was this window's own, already shown.
    Nothing,
    /// Apply these ops to the project shown.
    Apply(Vec<Op>),
    /// Show this project instead (someone else's ops arrived under this window's unconfirmed
    /// ones, which are replayed on top).
    Replace(Box<Project>),
}

pub struct Replica {
    /// This window's peer number.
    pub me: u32,
    /// The last batch applied.
    pub seq: u64,
    confirmed: Project,
    /// Own submissions not yet back from the host: (local number, ops).
    pending: VecDeque<(u64, Vec<Op>)>,
    next_local: u64,
}

impl Replica {
    pub fn new(me: u32, snapshot: Project, seq: u64) -> Self {
        Replica { me, seq, confirmed: snapshot, pending: VecDeque::new(), next_local: 1 }
    }

    /// Record ops this window made; returns the local number to submit them under.
    pub fn local(&mut self, ops: Vec<Op>) -> u64 {
        let local = self.next_local;
        self.next_local += 1;
        self.pending.push_back((local, ops));
        local
    }

    /// Own submissions not confirmed yet, oldest first (to send again after reconnecting).
    pub fn unconfirmed(&self) -> impl Iterator<Item = &(u64, Vec<Op>)> {
        self.pending.iter()
    }

    pub fn has_unconfirmed(&self) -> bool {
        !self.pending.is_empty()
    }

    /// What the window should show: the confirmed project with own ops on top.
    pub fn visible(&self) -> Project {
        let mut p = self.confirmed.clone();
        for (_, ops) in &self.pending {
            apply_all(&mut p, ops);
        }
        p
    }

    pub fn confirmed(&self) -> &Project {
        &self.confirmed
    }

    /// A batch from the host.
    pub fn remote(&mut self, b: &Batch) -> Update {
        if b.seq <= self.seq {
            return Update::Nothing;
        }
        self.seq = b.seq;
        apply_all(&mut self.confirmed, &b.ops);
        if b.author == self.me {
            while self.pending.front().is_some_and(|(l, _)| *l <= b.local) {
                self.pending.pop_front();
            }
            // Same ops on the same base in the same order: the shown project already matches.
            Update::Nothing
        } else if self.pending.is_empty() {
            Update::Apply(b.ops.clone())
        } else {
            Update::Replace(Box::new(self.visible()))
        }
    }

    /// Start over from a fresh snapshot (a reconnect the host could not fill in with missed
    /// batches). Unconfirmed ops stay, to be sent again.
    pub fn reset(&mut self, snapshot: Project, seq: u64) -> Project {
        self.confirmed = snapshot;
        self.seq = seq;
        self.visible()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collab::ops::diff;

    fn shape_x(p: &Project, i: usize) -> f32 {
        p.diagrams[0].shapes[i].x
    }

    fn base() -> Project {
        let mut p = Project::sample();
        let i = p.diagrams.iter().position(|d| d.shapes.len() >= 2).unwrap();
        p.diagrams.swap(0, i);
        p
    }

    #[test]
    fn own_echo_changes_nothing_and_foreign_ops_apply() {
        let b0 = base();
        let mut r = Replica::new(1, b0.clone(), 0);
        let mut shown = b0.clone();
        shown.diagrams[0].shapes[0].x = 10.0;
        let ops = diff(&b0, &shown);
        let local = r.local(ops.clone());
        assert!(matches!(r.remote(&Batch { seq: 1, author: 1, local, ops }), Update::Nothing));
        assert!(!r.has_unconfirmed());

        let mut other = shown.clone();
        other.diagrams[0].shapes[1].x = 20.0;
        let ops = diff(&shown, &other);
        match r.remote(&Batch { seq: 2, author: 2, local: 1, ops }) {
            Update::Apply(ops) => apply_all(&mut shown, &ops),
            u => panic!("{u:?}"),
        }
        assert_eq!((shape_x(&shown, 0), shape_x(&shown, 1)), (10.0, 20.0));
        // A batch seen twice is ignored.
        assert!(matches!(r.remote(&Batch { seq: 2, author: 2, local: 1, ops: vec![] }), Update::Nothing));
    }

    #[test]
    fn foreign_ops_go_under_unconfirmed_ones() {
        let b0 = base();
        let mut r = Replica::new(1, b0.clone(), 0);
        // Mine: shape 0 to x=1 (not confirmed yet).
        let mut mine = b0.clone();
        mine.diagrams[0].shapes[0].x = 1.0;
        let my_ops = diff(&b0, &mine);
        let local = r.local(my_ops.clone());
        // Theirs, ordered first by the host: shape 0 to x=2 and shape 1 to x=3.
        let mut theirs = b0.clone();
        theirs.diagrams[0].shapes[0].x = 2.0;
        theirs.diagrams[0].shapes[1].x = 3.0;
        let their_ops = diff(&b0, &theirs);
        let shown = match r.remote(&Batch { seq: 1, author: 2, local: 1, ops: their_ops }) {
            Update::Replace(p) => *p,
            u => panic!("{u:?}"),
        };
        // Mine is on top (it is later in the host's order).
        assert_eq!((shape_x(&shown, 0), shape_x(&shown, 1)), (1.0, 3.0));
        assert!(matches!(r.remote(&Batch { seq: 2, author: 1, local, ops: my_ops }), Update::Nothing));
        assert_eq!(serde_json::to_value(r.confirmed()).unwrap(), serde_json::to_value(&shown).unwrap());
    }
}
