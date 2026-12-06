//! Changes to a project as small, field-level operations, for shared sessions.
//!
//! The window edits its project in place as always; `diff` compares the project with the last
//! state everyone agreed on and turns the difference into `Op`s. `apply` replays an op on
//! another copy. The session host puts every op in one order and every window applies them in
//! that order, so all copies end up the same. When two people change the same field, the op
//! the host received last wins.

use crate::model::{Connector, Diagram, Folder, Project, Shape};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

mod erased_json {
    /// A value `diff` can turn into JSON behind a `dyn` reference.
    pub trait Json {
        fn json(&self) -> serde_json::Value;
    }
    impl<T: serde::Serialize> Json for T {
        fn json(&self) -> serde_json::Value {
            serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
        }
    }
}

/// Changed top-level fields of an element, as JSON. `null` means the field went back to its
/// default (it is left out of the saved file).
pub type Fields = Map<String, Value>;

/// One change to a project.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    /// The project's name, author, description or options.
    Project { fields: Fields },
    /// Change a folder, or make it when `create` (then `fields` is the whole folder).
    PutFolder { id: u64, create: bool, fields: Fields },
    DelFolder { id: u64 },
    FolderOrder { ids: Vec<u64> },
    /// Change a diagram's own fields (not its shapes or lines), or make it when `create`
    /// (then `fields` is the whole diagram, shapes and lines included).
    PutDiagram { id: u64, create: bool, fields: Fields },
    DelDiagram { id: u64 },
    DiagramOrder { ids: Vec<u64> },
    PutShape { diagram: u64, id: u64, create: bool, fields: Fields },
    DelShape { diagram: u64, id: u64 },
    /// Drawing order of a diagram's shapes.
    ShapeOrder { diagram: u64, ids: Vec<u64> },
    PutConn { diagram: u64, id: u64, create: bool, fields: Fields },
    DelConn { diagram: u64, id: u64 },
    ConnOrder { diagram: u64, ids: Vec<u64> },
}

/// Project fields that ops carry (the rest are diagrams, folders and the id counter).
const PROJECT_FIELDS: [&str; 4] = ["name", "author", "description", "options"];
/// Diagram fields carried by shape and line ops instead of `PutDiagram`.
const DIAGRAM_CHILDREN: [&str; 2] = ["shapes", "connectors"];

fn object<T: Serialize>(v: &T) -> Fields {
    match serde_json::to_value(v) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

/// Fields of `b` that differ from `a`; a field `b` leaves out becomes `null`.
fn changed(a: &Fields, b: &Fields, skip: &[&str]) -> Fields {
    let mut out = Map::new();
    for (k, v) in b {
        if !skip.contains(&k.as_str()) && a.get(k) != Some(v) {
            out.insert(k.clone(), v.clone());
        }
    }
    for k in a.keys() {
        if !skip.contains(&k.as_str()) && !b.contains_key(k) {
            out.insert(k.clone(), Value::Null);
        }
    }
    out
}

/// `fields` laid over `target`; a `null` field is removed so it takes its default.
fn patch<T: Serialize + DeserializeOwned>(target: &mut T, fields: &Fields) -> bool {
    let mut obj = object(target);
    for (k, v) in fields {
        if v.is_null() {
            obj.remove(k);
        } else {
            obj.insert(k.clone(), v.clone());
        }
    }
    match serde_json::from_value(Value::Object(obj)) {
        Ok(t) => {
            *target = t;
            true
        }
        Err(_) => false,
    }
}

/// Elements with an id that `diff` and `apply` treat alike.
trait Item: Serialize + DeserializeOwned + PartialEq + Clone {
    fn id(&self) -> u64;
}
impl Item for Shape {
    fn id(&self) -> u64 {
        self.id
    }
}
impl Item for Connector {
    fn id(&self) -> u64 {
        self.id
    }
}
impl Item for Folder {
    fn id(&self) -> u64 {
        self.id
    }
}
impl Item for Diagram {
    fn id(&self) -> u64 {
        self.id
    }
}

/// What changed between two lists of elements: (id, created, fields) puts, deleted ids, and
/// the new order when `apply` would not arrive at it by itself.
struct ListDiff {
    puts: Vec<(u64, bool, Fields)>,
    dels: Vec<u64>,
    order: Option<Vec<u64>>,
}

fn diff_list<T: Item>(a: &[T], b: &[T], skip: &[&str]) -> ListDiff {
    let old: HashMap<u64, &T> = a.iter().map(|x| (x.id(), x)).collect();
    let new_ids: HashSet<u64> = b.iter().map(|x| x.id()).collect();
    let mut puts = Vec::new();
    for x in b {
        match old.get(&x.id()) {
            None => puts.push((x.id(), true, object(x))),
            Some(o) if *o != x => {
                let f = changed(&object(*o), &object(x), skip);
                if !f.is_empty() {
                    puts.push((x.id(), false, f));
                }
            }
            _ => {}
        }
    }
    let dels: Vec<u64> = a.iter().map(|x| x.id()).filter(|id| !new_ids.contains(id)).collect();
    // `apply` keeps survivors in place and adds new elements at the end.
    let mut expected: Vec<u64> = a.iter().map(|x| x.id()).filter(|id| new_ids.contains(id)).collect();
    expected.extend(b.iter().map(|x| x.id()).filter(|id| !old.contains_key(id)));
    let wanted: Vec<u64> = b.iter().map(|x| x.id()).collect();
    let order = (expected != wanted).then_some(wanted);
    ListDiff { puts, dels, order }
}

/// The ops that turn `a` into `b`. `diff(b, a)` undoes them.
pub fn diff(a: &Project, b: &Project) -> Vec<Op> {
    let mut ops = Vec::new();
    // Compared field by field: serializing the whole project would include every diagram.
    let mut fields = Map::new();
    let mut field = |k: &str, v: &dyn erased_json::Json| {
        fields.insert(k.to_string(), v.json());
    };
    if a.name != b.name {
        field("name", &b.name);
    }
    if a.author != b.author {
        field("author", &b.author);
    }
    if a.description != b.description {
        field("description", &b.description);
    }
    if a.options != b.options {
        field("options", &b.options);
    }
    if !fields.is_empty() {
        ops.push(Op::Project { fields });
    }

    if a.folders != b.folders {
        let l = diff_list(&a.folders, &b.folders, &[]);
        ops.extend(l.puts.into_iter().map(|(id, create, fields)| Op::PutFolder { id, create, fields }));
        ops.extend(l.dels.into_iter().map(|id| Op::DelFolder { id }));
        ops.extend(l.order.map(|ids| Op::FolderOrder { ids }));
    }

    if a.diagrams != b.diagrams {
        let l = diff_list(&a.diagrams, &b.diagrams, &DIAGRAM_CHILDREN);
        for (id, create, fields) in l.puts {
            if !fields.is_empty() || create {
                ops.push(Op::PutDiagram { id, create, fields });
            }
        }
        // Shapes and lines of diagrams both sides have.
        for db in &b.diagrams {
            let Some(da) = a.diagram(db.id) else { continue };
            if da == db {
                continue;
            }
            let diagram = db.id;
            if da.shapes != db.shapes {
                let l = diff_list(&da.shapes, &db.shapes, &[]);
                ops.extend(l.puts.into_iter().map(|(id, create, fields)| Op::PutShape { diagram, id, create, fields }));
                ops.extend(l.dels.into_iter().map(|id| Op::DelShape { diagram, id }));
                ops.extend(l.order.map(|ids| Op::ShapeOrder { diagram, ids }));
            }
            if da.connectors != db.connectors {
                let l = diff_list(&da.connectors, &db.connectors, &[]);
                ops.extend(l.puts.into_iter().map(|(id, create, fields)| Op::PutConn { diagram, id, create, fields }));
                ops.extend(l.dels.into_iter().map(|id| Op::DelConn { diagram, id }));
                ops.extend(l.order.map(|ids| Op::ConnOrder { diagram, ids }));
            }
        }
        ops.extend(l.dels.into_iter().map(|id| Op::DelDiagram { id }));
        ops.extend(l.order.map(|ids| Op::DiagramOrder { ids }));
    }
    ops
}

/// Change or make an element. A change to an element that is gone (someone deleted it) is
/// dropped.
fn put<T: Item>(list: &mut Vec<T>, id: u64, create: bool, fields: &Fields) {
    if let Some(x) = list.iter_mut().find(|x| x.id() == id) {
        patch(x, fields);
    } else if create {
        if let Ok(x) = serde_json::from_value::<T>(Value::Object(fields.clone())) {
            if x.id() == id {
                list.push(x);
            }
        }
    }
}

/// Put the listed elements in the listed order; elements the list does not name (made by
/// someone else meanwhile) follow in their current order.
fn reorder<T: Item>(list: &mut Vec<T>, ids: &[u64]) {
    let rank: HashMap<u64, usize> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
    let mut items: Vec<(usize, usize, T)> = list.drain(..).enumerate().map(|(i, x)| (rank.get(&x.id()).copied().unwrap_or(usize::MAX), i, x)).collect();
    items.sort_by_key(|(r, i, _)| (*r, *i));
    list.extend(items.into_iter().map(|(_, _, x)| x));
}

/// Replay one op on `p`. Ops about things that are gone do nothing.
pub fn apply(p: &mut Project, op: &Op) {
    match op {
        Op::Project { fields } => {
            let next_id = p.next_id;
            let blocks = std::mem::take(&mut p.id_blocks);
            // Only the project's own fields: never diagrams, folders or the id counter.
            let own: Fields = fields.iter().filter(|(k, _)| PROJECT_FIELDS.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
            patch(p, &own);
            p.next_id = next_id;
            p.id_blocks = blocks;
        }
        Op::PutFolder { id, create, fields } => put(&mut p.folders, *id, *create, fields),
        Op::DelFolder { id } => p.folders.retain(|f| f.id != *id),
        Op::FolderOrder { ids } => reorder(&mut p.folders, ids),
        Op::PutDiagram { id, create, fields } => {
            if let Some(d) = p.diagram_mut(*id) {
                let own: Fields = fields.iter().filter(|(k, _)| !DIAGRAM_CHILDREN.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
                patch(d, &own);
            } else {
                put(&mut p.diagrams, *id, *create, fields);
            }
        }
        Op::DelDiagram { id } => p.diagrams.retain(|d| d.id != *id),
        Op::DiagramOrder { ids } => reorder(&mut p.diagrams, ids),
        Op::PutShape { diagram, id, create, fields } => {
            if let Some(d) = p.diagram_mut(*diagram) {
                put(&mut d.shapes, *id, *create, fields);
            }
        }
        Op::DelShape { diagram, id } => {
            if let Some(d) = p.diagram_mut(*diagram) {
                d.shapes.retain(|s| s.id != *id);
            }
        }
        Op::ShapeOrder { diagram, ids } => {
            if let Some(d) = p.diagram_mut(*diagram) {
                reorder(&mut d.shapes, ids);
            }
        }
        Op::PutConn { diagram, id, create, fields } => {
            if let Some(d) = p.diagram_mut(*diagram) {
                put(&mut d.connectors, *id, *create, fields);
            }
        }
        Op::DelConn { diagram, id } => {
            if let Some(d) = p.diagram_mut(*diagram) {
                d.connectors.retain(|c| c.id != *id);
            }
        }
        Op::ConnOrder { diagram, ids } => {
            if let Some(d) = p.diagram_mut(*diagram) {
                reorder(&mut d.connectors, ids);
            }
        }
    }
}

pub fn apply_all(p: &mut Project, ops: &[Op]) {
    for op in ops {
        apply(p, op);
    }
}

/// Lines left with a missing end after ops from different people met (one deleted a shape
/// while another drew a line to it). The session host sends these deletions to everyone.
pub fn dangling(p: &Project) -> Vec<Op> {
    let mut ops = Vec::new();
    for d in &p.diagrams {
        let mut alive: HashSet<u64> = d.shapes.iter().map(|s| s.id).collect();
        // A line may end on another line; drop lines until none is left hanging.
        let mut conns: Vec<&Connector> = d.connectors.iter().collect();
        loop {
            alive.extend(conns.iter().map(|c| c.id));
            let (keep, gone): (Vec<&Connector>, Vec<&Connector>) = conns.iter().partition(|c| alive.contains(&c.from) && alive.contains(&c.to));
            if gone.is_empty() {
                break;
            }
            for c in gone {
                alive.remove(&c.id);
                ops.push(Op::DelConn { diagram: d.id, id: c.id });
            }
            alive = d.shapes.iter().map(|s| s.id).collect();
            conns = keep;
        }
    }
    ops
}

/// The fields an op changes, as the element in `p` has them now (None: it is gone, or the op
/// changes no fields).
fn fields_now(p: &Project, op: &Op) -> Option<Fields> {
    fn of<T: Item>(list: &[T], id: u64) -> Option<Fields> {
        list.iter().find(|x| x.id() == id).map(|x| object(x))
    }
    match op {
        Op::Project { .. } => Some(object(p)),
        Op::PutFolder { id, .. } => of(&p.folders, *id),
        Op::PutDiagram { id, .. } => of(&p.diagrams, *id),
        Op::PutShape { diagram, id, .. } => of(&p.diagram(*diagram)?.shapes, *id),
        Op::PutConn { diagram, id, .. } => of(&p.diagram(*diagram)?.connectors, *id),
        _ => None,
    }
}

/// The changed fields of a put or project op, mutable.
fn op_fields(op: &mut Op) -> Option<&mut Fields> {
    match op {
        Op::Project { fields } | Op::PutFolder { fields, .. } | Op::PutDiagram { fields, .. } | Op::PutShape { fields, .. } | Op::PutConn { fields, .. } => Some(fields),
        _ => None,
    }
}

fn is_create(op: &Op) -> bool {
    matches!(op, Op::PutFolder { create: true, .. } | Op::PutDiagram { create: true, .. } | Op::PutShape { create: true, .. } | Op::PutConn { create: true, .. })
}

/// Same element (or the project) as another op.
fn same_target(a: &Op, b: &Op) -> bool {
    match (a, b) {
        (Op::Project { .. }, Op::Project { .. }) => true,
        (Op::PutFolder { id: x, .. }, Op::PutFolder { id: y, .. }) => x == y,
        (Op::PutDiagram { id: x, .. }, Op::PutDiagram { id: y, .. }) => x == y,
        (Op::PutShape { diagram: d, id: x, .. }, Op::PutShape { diagram: e, id: y, .. }) | (Op::PutConn { diagram: d, id: x, .. }, Op::PutConn { diagram: e, id: y, .. }) => d == e && x == y,
        _ => false,
    }
}

/// The ops that take back one person's changes: `parts` are (ops sent, ops that undo them)
/// in the order they were made. A field someone else changed since keeps their value: undo
/// takes back only what is still as this person left it.
pub fn undo_ops(p: &Project, parts: &[(Vec<Op>, Vec<Op>)]) -> Vec<Op> {
    let mut now = p.clone();
    let mut out = Vec::new();
    for (sent, back) in parts.iter().rev() {
        let mut step = Vec::new();
        for op in back {
            let mut op = op.clone();
            if !is_create(&op) {
                if let Some(cur) = fields_now(&now, &op) {
                    let mine = sent.iter().find(|s| same_target(s, &op)).and_then(|s| match s {
                        Op::Project { fields } | Op::PutFolder { fields, .. } | Op::PutDiagram { fields, .. } | Op::PutShape { fields, .. } | Op::PutConn { fields, .. } => Some(fields.clone()),
                        _ => None,
                    });
                    let Some(fields) = op_fields(&mut op) else { continue };
                    fields.retain(|k, _| match mine.as_ref().and_then(|m| m.get(k)) {
                        // still what this person set (a field set to its default is left out)
                        Some(v) => cur.get(k).unwrap_or(&Value::Null) == v,
                        None => true,
                    });
                    if fields.is_empty() {
                        continue;
                    }
                } else if op_fields(&mut op).is_some() {
                    // the element is gone: nothing to put back
                    continue;
                }
            }
            apply(&mut now, &op);
            step.push(op);
        }
        out.extend(step);
    }
    out
}

/// Diagrams an op touches (None = the project or its folders).
pub fn diagram_of(op: &Op) -> Option<u64> {
    match op {
        Op::PutDiagram { id, .. } | Op::DelDiagram { id } => Some(*id),
        Op::PutShape { diagram, .. } | Op::DelShape { diagram, .. } | Op::ShapeOrder { diagram, .. } | Op::PutConn { diagram, .. } | Op::DelConn { diagram, .. } | Op::ConnOrder { diagram, .. } => Some(*diagram),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConnKind, DiagramKind, ShapeKind};

    fn json(p: &Project) -> Value {
        let mut v = serde_json::to_value(p).unwrap();
        v.as_object_mut().unwrap().remove("next_id");
        v
    }

    fn roundtrip(a: &Project, b: &Project) {
        let ops = diff(a, b);
        let mut c = a.clone();
        apply_all(&mut c, &ops);
        assert_eq!(json(&c), json(b), "ops: {ops:#?}");
        // And back.
        let back = diff(b, a);
        apply_all(&mut c, &back);
        assert_eq!(json(&c), json(a));
    }

    fn first_with_shapes(p: &Project) -> usize {
        p.diagrams.iter().position(|d| d.shapes.len() >= 3 && !d.connectors.is_empty()).unwrap()
    }

    #[test]
    fn no_change_no_ops() {
        let a = Project::sample();
        assert!(diff(&a, &a.clone()).is_empty());
    }

    #[test]
    fn edits_roundtrip() {
        let a = Project::sample();
        let i = first_with_shapes(&a);
        let mut b = a.clone();
        b.name = "Renamed".into();
        b.options.font = "Serif".into();
        let d = &mut b.diagrams[i];
        d.name = "Other".into();
        d.shapes[0].x += 40.0;
        d.shapes[0].name = "Moved".into();
        d.shapes[1].fill = Some([1, 2, 3, 255]);
        d.shapes[1].markers.push("star".into());
        let gone = d.shapes.remove(2).id;
        d.connectors.retain(|c| c.from != gone && c.to != gone);
        d.connectors[0].points.push((5.0, 6.0));
        d.shapes.swap(0, 1);
        roundtrip(&a, &b);
    }

    #[test]
    fn tagged_values_roundtrip() {
        let a = Project::sample();
        let i = first_with_shapes(&a);
        let mut b = a.clone();
        b.diagrams[i].shapes[0].tagged_values = crate::model::tagged_values_from_text("author=kim\nfinal");
        roundtrip(&a, &b);
        // and cleared again: the field goes back to its default
        roundtrip(&b, &a);
    }

    #[test]
    fn create_and_delete_diagrams_and_folders() {
        let a = Project::sample();
        let mut b = a.clone();
        let f = b.add_folder("Shared", None);
        let id = b.add_diagram(DiagramKind::Class, None);
        let sid = b.fresh_id();
        let d = b.diagram_mut(id).unwrap();
        d.folder = Some(f);
        d.shapes.push(Shape { name: "New".into(), ..Shape::new(sid, ShapeKind::Class, 10.0, 10.0, 100.0, 60.0) });
        b.diagrams.remove(0);
        b.diagrams.swap(0, 1);
        roundtrip(&a, &b);
    }

    #[test]
    fn field_back_to_default_is_null() {
        let a = Project::sample();
        let i = first_with_shapes(&a);
        let mut b = a.clone();
        b.diagrams[i].shapes[0].markers = vec!["star".into()];
        let mut c = b.clone();
        c.diagrams[i].shapes[0].markers.clear();
        let ops = diff(&b, &c);
        assert!(matches!(&ops[..], [Op::PutShape { fields, .. }] if fields.get("markers") == Some(&Value::Null)));
        roundtrip(&b, &c);
    }

    #[test]
    fn concurrent_edits_to_different_fields_both_win() {
        let base = Project::sample();
        let i = first_with_shapes(&base);
        let (mut x, mut y) = (base.clone(), base.clone());
        x.diagrams[i].shapes[0].name = "From X".into();
        y.diagrams[i].shapes[0].x = 999.0;
        let (ox, oy) = (diff(&base, &x), diff(&base, &y));
        let mut host = base.clone();
        apply_all(&mut host, &ox);
        apply_all(&mut host, &oy);
        let s = &host.diagrams[i].shapes[0];
        assert_eq!((s.name.as_str(), s.x), ("From X", 999.0));
    }

    #[test]
    fn edit_of_deleted_shape_is_dropped() {
        let base = Project::sample();
        let i = first_with_shapes(&base);
        let sid = base.diagrams[i].shapes[0].id;
        let (mut x, mut y) = (base.clone(), base.clone());
        x.diagrams[i].shapes.retain(|s| s.id != sid);
        y.diagrams[i].shapes[0].x += 5.0;
        let mut host = base.clone();
        apply_all(&mut host, &diff(&base, &x));
        apply_all(&mut host, &diff(&base, &y));
        assert!(host.diagrams[i].shape(sid).is_none());
    }

    #[test]
    fn dangling_lines_are_found() {
        let base = Project::sample();
        let i = first_with_shapes(&base);
        let c = base.diagrams[i].connectors[0].clone();
        let mut p = base.clone();
        p.diagrams[i].shapes.retain(|s| s.id != c.from);
        let did = p.diagrams[i].id;
        // A line attached to the dangling line goes too.
        let extra = p.fresh_id();
        p.diagrams[i].connectors.push(Connector { id: extra, from: c.id, to: c.to, ..c.clone() });
        let ops = dangling(&p);
        assert!(ops.contains(&Op::DelConn { diagram: did, id: c.id }));
        assert!(ops.contains(&Op::DelConn { diagram: did, id: extra }));
        apply_all(&mut p, &ops);
        assert!(dangling(&p).is_empty());
    }

    /// Two people edit at once; the host orders their ops; each window keeps its own unsent
    /// ops on top of what the host confirmed. Once everything is delivered, all agree.
    #[test]
    fn host_order_converges() {
        let base = Project::sample();
        let i = first_with_shapes(&base);
        let did = base.diagrams[i].id;
        let mut host = base.clone();
        let a_blocks = host.grant_ids(100);
        let b_blocks = host.grant_ids(100);

        // Window A adds a shape and renames shape 0; window B moves shape 0 and deletes shape 1.
        let mut a = base.clone();
        a.id_blocks = vec![a_blocks.clone()];
        let nid = a.fresh_id();
        a.diagrams[i].shapes.push(Shape { name: "A's".into(), ..Shape::new(nid, ShapeKind::Class, 1.0, 2.0, 100.0, 60.0) });
        a.diagrams[i].shapes[0].name = "A".into();
        let a_ops = diff(&base, &a);

        let mut b = base.clone();
        b.id_blocks = vec![b_blocks.clone()];
        let mid = b.fresh_id();
        assert_ne!(nid, mid);
        b.diagrams[i].shapes[0].x = 77.0;
        let gone = b.diagrams[i].shapes.remove(1).id;
        b.diagrams[i].connectors.push(Connector { id: mid, kind: ConnKind::Association, from: gone, to: nid, ..base.diagrams[i].connectors[0].clone() });
        let b_ops = diff(&base, &b);

        // Host order: A then B, then the host's clean-up.
        let mut log = Vec::new();
        for ops in [&a_ops, &b_ops] {
            apply_all(&mut host, ops);
            log.extend(ops.iter().cloned());
            let fix = dangling(&host);
            apply_all(&mut host, &fix);
            log.extend(fix);
        }
        // Every window replays the log from base.
        for _ in 0..2 {
            let mut w = base.clone();
            apply_all(&mut w, &log);
            assert_eq!(json(&w), json(&host));
        }
        let d = host.diagram(did).unwrap();
        assert_eq!(d.shapes[0].name, "A");
        assert_eq!(d.shapes[0].x, 77.0);
        assert!(d.shape(gone).is_none());
        assert!(d.shape(nid).is_some());
        assert!(d.connectors.iter().all(|c| c.id != mid));
    }

    #[test]
    fn id_blocks_never_overlap() {
        let mut host = Project::sample();
        host.repair_ids();
        let a = host.grant_ids(10);
        let b = host.grant_ids(10);
        let own = host.fresh_id();
        assert!(a.end <= b.start && !a.contains(&own) && !b.contains(&own));
        let mut w = host.clone();
        w.id_blocks = vec![a.clone(), b.clone()];
        let ids: Vec<u64> = (0..20).map(|_| w.fresh_id()).collect();
        assert_eq!(ids, a.clone().chain(b.clone()).collect::<Vec<_>>());
        assert_eq!(w.ids_left(), 0);
    }

    fn base_shapes() -> (Project, usize) {
        let p = Project::sample();
        let i = first_with_shapes(&p);
        (p, i)
    }

    /// A change of mine, as the window records it: (sent, undo).
    fn part(a: &Project, b: &Project) -> (Vec<Op>, Vec<Op>) {
        (diff(a, b), diff(b, a))
    }

    #[test]
    fn undo_takes_back_only_my_change() {
        let (base, i) = base_shapes();
        let mut mine = base.clone();
        mine.diagrams[i].shapes[0].x += 50.0;
        mine.diagrams[i].shapes[0].name = "Mine".into();
        let parts = vec![part(&base, &mine)];
        // Someone else then renames the same shape and moves another one.
        let mut now = mine.clone();
        now.diagrams[i].shapes[0].name = "Theirs".into();
        now.diagrams[i].shapes[1].y += 30.0;
        let ops = undo_ops(&now, &parts);
        apply_all(&mut now, &ops);
        let s = &now.diagrams[i].shapes;
        assert_eq!(s[0].x, base.diagrams[i].shapes[0].x, "my move is taken back");
        assert_eq!(s[0].name, "Theirs", "their later name stays");
        assert_eq!(s[1].y, base.diagrams[i].shapes[1].y + 30.0, "their move stays");
    }

    #[test]
    fn undo_steps_of_a_drag_in_order() {
        let (base, i) = base_shapes();
        let mut a = base.clone();
        a.diagrams[i].shapes[0].x = 10.0;
        let mut b = a.clone();
        b.diagrams[i].shapes[0].x = 20.0;
        let parts = vec![part(&base, &a), part(&a, &b)];
        let mut now = b.clone();
        let ops = undo_ops(&now, &parts);
        apply_all(&mut now, &ops);
        assert_eq!(json(&now), json(&base));
    }

    #[test]
    fn undo_create_and_delete() {
        let (base, i) = base_shapes();
        let mut made = base.clone();
        let id = made.fresh_id();
        made.diagrams[i].shapes.push(Shape { name: "New".into(), ..Shape::new(id, ShapeKind::Class, 0.0, 0.0, 100.0, 60.0) });
        let gone = made.diagrams[i].shapes.remove(0);
        made.diagrams[i].connectors.retain(|c| c.from != gone.id && c.to != gone.id);
        let parts = vec![part(&base, &made)];
        let mut now = made.clone();
        let ops = undo_ops(&now, &parts);
        apply_all(&mut now, &ops);
        assert!(now.diagrams[i].shape(id).is_none());
        assert!(now.diagrams[i].shape(gone.id).is_some());
        assert_eq!(json(&now), json(&base));
        // An element someone deleted meanwhile is not brought back by undoing my edit of it.
        let mut moved = base.clone();
        moved.diagrams[i].shapes[1].x += 5.0;
        let parts = vec![part(&base, &moved)];
        let mut now = moved.clone();
        let sid = now.diagrams[i].shapes.remove(1).id;
        let ops = undo_ops(&now, &parts);
        apply_all(&mut now, &ops);
        assert!(now.diagrams[i].shape(sid).is_none());
    }

    #[test]
    fn ops_serialize() {
        let op = Op::DelShape { diagram: 1, id: 2 };
        let s = serde_json::to_string(&op).unwrap();
        assert_eq!(s, r#"{"op":"del_shape","diagram":1,"id":2}"#);
        assert_eq!(serde_json::from_str::<Op>(&s).unwrap(), op);
    }
}
