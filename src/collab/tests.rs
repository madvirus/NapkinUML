//! Sessions over real TCP connections on this computer.

use super::client::{self, Client, Welcome};
use super::host::Host;
use super::ops::{apply_all, diff};
use super::proto::{Presence, HOST_PEER};
use super::replica::{Replica, Update};
use super::{Event, Session};
use crate::model::Project;
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(5);

fn ctx() -> egui::Context {
    egui::Context::default()
}

fn host(p: &Project) -> Host {
    Host::start(p, 0, "Host", [200, 0, 0], ctx()).unwrap().0
}

fn join(h: &Host, name: &str) -> (Client, Welcome) {
    Client::connect(&format!("127.0.0.1:{}", h.port), &h.code, name, [0, 0, 200], None, ctx()).unwrap()
}

/// The next event `pick` accepts, skipping others.
fn wait<T>(s: &Session, mut pick: impl FnMut(Event) -> Option<T>) -> T {
    let end = Instant::now() + WAIT;
    while Instant::now() < end {
        match s.try_recv() {
            Some(e) => {
                if let Some(t) = pick(e) {
                    return t;
                }
            }
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    }
    panic!("no event in time");
}

/// A window in a session: its session, replica and shown project.
struct Window {
    s: Session,
    r: Replica,
    shown: Project,
}

impl Window {
    /// Send what changed in `shown` since `before`.
    fn edit(&mut self, f: impl FnOnce(&mut Project)) {
        let before = self.shown.clone();
        f(&mut self.shown);
        let ops = diff(&before, &self.shown);
        let local = self.r.local(ops.clone());
        self.s.submit(local, ops);
    }

    /// Handle batches until the replica reached `seq`.
    fn sync_to(&mut self, seq: u64) {
        while self.r.seq < seq {
            self.step();
        }
    }

    /// Handle batches until the host sent back all of this window's own ops.
    fn sync_own(&mut self) {
        while self.r.has_unconfirmed() {
            self.step();
        }
    }

    fn step(&mut self) {
        let b = wait(&self.s, |e| match e {
            Event::Batch(b) => Some(b),
            _ => None,
        });
        match self.r.remote(&b) {
            Update::Nothing => {}
            Update::Apply(ops) => apply_all(&mut self.shown, &ops),
            Update::Replace(p) => self.shown = *p,
        }
    }
}

fn json(p: &Project) -> serde_json::Value {
    let mut v = serde_json::to_value(p).unwrap();
    v.as_object_mut().unwrap().remove("next_id");
    v
}

fn busy_diagram(p: &Project) -> usize {
    p.diagrams.iter().position(|d| d.shapes.len() >= 3).unwrap()
}

#[test]
fn wrong_code_is_denied() {
    let h = host(&Project::sample());
    let Err(err) = Client::connect(&format!("127.0.0.1:{}", h.port), "WRONGCODE1", "X", [0; 3], None, ctx()) else { panic!("joined with a wrong code") };
    assert!(err.to_string().contains("Wrong invitation code"), "{err}");
}

#[test]
fn guests_and_host_converge() {
    let base = Project::sample();
    let i = busy_diagram(&base);
    let h = host(&base);
    let (c1, w1) = join(&h, "One");
    let (c2, w2) = join(&h, "Two");
    assert_ne!(w1.peer, w2.peer);
    assert!(w2.peers.iter().any(|p| p.name == "One") && w2.peers.iter().any(|p| p.peer == HOST_PEER));
    assert!(w2.peers.iter().any(|p| p.peer == w2.peer && p.name == "Two"), "the newcomer is listed too");
    let snap1 = w1.snapshot.unwrap();
    assert_eq!(json(&snap1), json(&base));

    let mut a = Window { r: Replica::new(HOST_PEER, base.clone(), 0), shown: base.clone(), s: Session::Host(h) };
    let mut b = Window { r: Replica::new(w1.peer, snap1.clone(), w1.seq), shown: snap1, s: Session::Guest(c1) };
    let snap2 = w2.snapshot.unwrap();
    let mut c = Window { r: Replica::new(w2.peer, snap2.clone(), w2.seq), shown: snap2, s: Session::Guest(c2) };

    // Everyone edits the same diagram at once, the same shape included.
    a.edit(|p| p.diagrams[i].shapes[0].name = "host name".into());
    b.edit(|p| p.diagrams[i].shapes[0].x = 123.0);
    c.edit(|p| {
        p.diagrams[i].shapes.remove(1);
    });
    b.edit(|p| p.diagrams[i].name = "Renamed by one".into());
    c.edit(|p| p.diagrams[i].shapes[0].name = "two's name".into());

    // Once every window's own ops are back, the host has ordered everything.
    for w in [&mut a, &mut b, &mut c] {
        w.sync_own();
    }
    let Session::Host(h) = &a.s else { unreachable!() };
    let (truth, end) = (h.project(), h.seq());
    assert!(end >= 5);
    for w in [&mut a, &mut b, &mut c] {
        w.sync_to(end);
        assert!(!w.r.has_unconfirmed());
        assert_eq!(json(&w.shown), json(&truth));
    }
    let d = &truth.diagrams[i];
    assert_eq!(d.name, "Renamed by one");
    assert_eq!(d.shapes[0].x, 123.0);
    assert_eq!(d.shapes[0].name, "two's name", "the later of two edits to one field wins");
    assert_eq!(d.shapes.len(), base.diagrams[i].shapes.len() - 1);
}

#[test]
fn presence_goes_to_others_only() {
    let h = host(&Project::sample());
    let (c1, w1) = join(&h, "One");
    let (c2, _) = join(&h, "Two");
    let (s0, s1, s2) = (Session::Host(h), Session::Guest(c1), Session::Guest(c2));
    s1.presence(Presence { peer: 999, diagram: Some(3), cursor: Some((1.0, 2.0)), selection: vec![7] });
    for s in [&s0, &s2] {
        let p = wait(s, |e| match e {
            Event::Presence(p) => Some(p),
            _ => None,
        });
        assert_eq!((p.peer, p.diagram, p.selection), (w1.peer, Some(3), vec![7]), "the host stamps the real sender");
    }
    std::thread::sleep(Duration::from_millis(100));
    while let Some(e) = s1.try_recv() {
        assert!(!matches!(e, Event::Presence(_)));
    }
}

#[test]
fn id_blocks_from_host_do_not_overlap() {
    let p = Project::sample();
    let (h, host_ids) = Host::start(&p, 0, "Host", [0; 3], ctx()).unwrap();
    let (c, w) = join(&h, "One");
    let s = Session::Guest(c);
    s.request_ids();
    let more = wait(&s, |e| match e {
        Event::Ids(r) => Some(r),
        _ => None,
    });
    let mut all: Vec<_> = host_ids.into_iter().chain(w.ids).chain([more]).collect();
    all.sort_by_key(|r| r.start);
    assert!(all.windows(2).all(|x| x[0].end <= x[1].start));
    let mut q = p.clone();
    q.repair_ids();
    assert!(all[0].start >= q.next_id, "never an id the project already uses");
}

#[test]
fn peers_join_and_leave() {
    let h = host(&Project::sample());
    let s0 = Session::Host(h);
    let Session::Host(h) = &s0 else { unreachable!() };
    let (c, w) = join(h, "One");
    let joined = wait(&s0, |e| match e {
        Event::PeerJoined(p) => Some(p),
        _ => None,
    });
    assert_eq!((joined.peer, joined.name.as_str()), (w.peer, "One"));
    drop(c);
    let left = wait(&s0, |e| match e {
        Event::PeerLeft(p) => Some(p),
        _ => None,
    });
    assert_eq!(left, w.peer);
}

#[test]
fn host_leaving_tells_guests() {
    let h = host(&Project::sample());
    let (c, _) = join(&h, "One");
    drop(h);
    let s = Session::Guest(c);
    wait(&s, |e| matches!(e, Event::Ended).then_some(()));
}

#[test]
fn repeated_wrong_codes_lock_out() {
    let h = host(&Project::sample());
    let addr = format!("127.0.0.1:{}", h.port);
    for _ in 0..super::host::MAX_FAILS {
        let Err(e) = Client::connect(&addr, "WRONGCODE1", "X", [0; 3], None, ctx()) else { panic!() };
        assert!(e.to_string().contains("Wrong invitation code"), "{e}");
    }
    // Even the right code is refused for a while now.
    let Err(e) = Client::connect(&addr, &h.code, "X", [0; 3], None, ctx()) else { panic!("not locked out") };
    assert!(e.to_string().contains("Too many"), "{e}");
}

#[test]
fn reconnect_gets_only_missed_batches() {
    let base = Project::sample();
    let i = busy_diagram(&base);
    let h = host(&base);
    let (c, w) = join(&h, "One");
    let peer = w.peer;
    let resume = c.resume(w.seq);
    client::cut(c);
    let s0 = Session::Host(h);
    wait(&s0, |e| matches!(e, Event::PeerLeft(_)).then_some(()));

    // The host edits while the guest is away.
    let mut shown = base.clone();
    shown.diagrams[i].shapes[0].x = 55.0;
    s0.submit(1, diff(&base, &shown));
    let Session::Host(h) = &s0 else { unreachable!() };
    let (c, w) = Client::connect(&format!("127.0.0.1:{}", h.port), &h.code, "One", [0; 3], Some(resume), ctx()).unwrap();
    assert_eq!(w.peer, peer, "same peer number again");
    assert!(w.snapshot.is_none());
    assert_eq!(w.missed.len(), 1);
    let mut r = Replica::new(peer, base.clone(), 0);
    let mut mine = base.clone();
    for b in &w.missed {
        if let Update::Apply(ops) = r.remote(b) {
            apply_all(&mut mine, &ops);
        }
    }
    assert_eq!(mine.diagrams[i].shapes[0].x, 55.0);
    drop(c);

    // Another session's resume, or one too far behind, gets a snapshot.
    let other = super::proto::Resume { session: "elsewhere".into(), peer, seq: 0 };
    let (_c, w) = Client::connect(&format!("127.0.0.1:{}", h.port), &h.code, "One", [0; 3], Some(other), ctx()).unwrap();
    assert!(w.snapshot.is_some());
    assert_ne!(w.peer, peer);
}
