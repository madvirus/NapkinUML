//! The window's side of a shared session (Project > Shared Session): hosting or joining one,
//! sending this window's edits and showing everyone else's.
//!
//! Each frame the project is compared with what the session last heard from this window; the
//! difference goes out as ops. Ops from others come back in the host's order and are laid
//! over the project (`Replica`).

use super::*;
use crate::collab::client::{Client, JoinError, Welcome};
use crate::collab::host::{Host, ID_BLOCK};
use crate::collab::ops::{apply_all, diagram_of, diff, undo_ops, Op};
use crate::collab::proto::{PeerInfo, Presence, Resume, HOST_PEER};
use crate::collab::replica::{Replica, Update};
use crate::collab::{Event, Session};
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// Edits go out at most this often (a drag sends its moves at this rate).
const SEND_EVERY: Duration = Duration::from_millis(50);

/// Edits apart by more than this (with no checkpoint between) are separate undo steps.
const STEP_PAUSE: Duration = Duration::from_millis(1500);
/// Undo steps kept.
const UNDO_KEEP: usize = 200;
/// How long a guest keeps trying to join again after its connection broke.
const RECONNECT_FOR: Duration = Duration::from_secs(60);
const RECONNECT_EVERY: Duration = Duration::from_secs(2);
/// A hosting window with a file saves the project this often while it has changes.
const AUTOSAVE_EVERY: Duration = Duration::from_secs(60);

/// One undoable change of this window: (ops sent, ops that take them back), oldest first.
struct Step {
    /// `UmlApp::checkpoints` when it began (u64::MAX: an undo or redo).
    gen: u64,
    /// When it last grew.
    at: Instant,
    parts: Vec<(Vec<Op>, Vec<Op>)>,
}

/// What sent ops are: an edit (and its checkpoint count, and whether a drag is going on),
/// or the result of undo or redo.
enum Record {
    Edit(u64, bool),
    Undo,
    Redo,
}

type Joining = Receiver<Result<(Client, Welcome), JoinError>>;

/// Colours offered to people in a session.
const PEER_COLORS: [[u8; 3]; 8] = [[220, 60, 60], [40, 130, 220], [40, 160, 80], [230, 140, 20], [150, 80, 200], [0, 160, 160], [210, 70, 150], [120, 120, 40]];

pub(super) struct Collab {
    session: Session,
    replica: Replica,
    /// The project as the session last heard of it from this window.
    synced: Project,
    pub(super) peers: Vec<PeerInfo>,
    pub(super) presence: HashMap<u32, Presence>,
    last_send: Instant,
    /// What this window last told the others about where it is.
    sent_presence: Presence,
    presence_at: Instant,
    ids_asked: bool,
    /// The invitation code (hosting: to show; joined: to join again) and the port hosted on.
    code: String,
    port: u16,
    /// Joined: the address.
    addr: String,
    /// This window's own changes for undo, and the undone ones for redo.
    undo_steps: Vec<Step>,
    redo_steps: Vec<Step>,
    /// Joined: trying to join again after the connection broke (and since when).
    reconnect: Option<(Joining, Instant)>,
    saved_at: Instant,
}

impl Collab {
    fn new(session: Session, replica: Replica, synced: Project, peers: Vec<PeerInfo>) -> Self {
        Collab { session, replica, synced, peers, presence: HashMap::new(), last_send: Instant::now(), sent_presence: Presence::default(), presence_at: Instant::now(), ids_asked: false, code: String::new(), port: 0, addr: String::new(), undo_steps: Vec::new(), redo_steps: Vec::new(), reconnect: None, saved_at: Instant::now() }
    }

    /// Send what changed in `p` since the session last heard from this window, and keep it
    /// for undo (or redo). False when nothing changed.
    fn send_local(&mut self, p: &Project, rec: Record) -> bool {
        let ops = diff(&self.synced, p);
        if ops.is_empty() {
            return false;
        }
        let back = diff(p, &self.synced);
        apply_all(&mut self.synced, &ops);
        let local = self.replica.local(ops.clone());
        // While joining again the ops wait in the replica; they are sent once back.
        if self.reconnect.is_none() {
            self.session.submit(local, ops.clone());
        }
        self.last_send = Instant::now();
        let now = Instant::now();
        let part = (ops, back);
        match rec {
            Record::Edit(gen, dragging) => {
                self.redo_steps.clear();
                match self.undo_steps.last_mut() {
                    Some(s) if s.gen == gen && (dragging || s.at.elapsed() < STEP_PAUSE) => {
                        s.parts.push(part);
                        s.at = now;
                    }
                    _ => {
                        self.undo_steps.push(Step { gen, at: now, parts: vec![part] });
                        if self.undo_steps.len() > UNDO_KEEP {
                            self.undo_steps.remove(0);
                        }
                    }
                }
            }
            Record::Undo => self.redo_steps.push(Step { gen: u64::MAX, at: now, parts: vec![part] }),
            Record::Redo => self.undo_steps.push(Step { gen: u64::MAX, at: now, parts: vec![part] }),
        }
        true
    }

    pub(super) fn reconnecting(&self) -> bool {
        self.reconnect.is_some()
    }

    pub(super) fn hosting(&self) -> bool {
        matches!(self.session, Session::Host(_))
    }

    pub(super) fn me(&self) -> u32 {
        self.session.me()
    }
}

pub(super) enum CollabDlg {
    Host { name: String, port: String, error: Option<String> },
    Join { name: String, addr: String, code: String, error: Option<String>, connecting: Option<Joining> },
    Info,
}

/// "ABCDEFGHJK" as "ABCDE-FGHJK", easier to read out.
fn show_code(code: &str) -> String {
    let (a, b) = code.split_at(code.len() / 2);
    format!("{a}-{b}")
}

/// This computer's address on its local network (no packet is sent to find it).
fn local_ip() -> Option<std::net::IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_unspecified()).then_some(ip)
}

/// A name on a coloured label, its top left at `at`.
fn name_tag(painter: &egui::Painter, at: Pos2, name: &str, color: Color32) {
    let galley = painter.layout_no_wrap(name.to_string(), egui::FontId::proportional(11.0), Color32::WHITE);
    let r = Rect::from_min_size(at, galley.size() + Vec2::new(8.0, 4.0));
    painter.rect_filled(r, 3.0, color);
    painter.galley(at + Vec2::new(4.0, 2.0), galley, Color32::WHITE);
}

fn color32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Show what a batch from the host means for the project shown (`Replica::remote`).
fn show_update(project: &mut Option<Project>, c: &mut Collab, u: Update) {
    match u {
        Update::Nothing => {}
        Update::Apply(ops) => {
            if let Some(p) = project.as_mut() {
                apply_all(p, &ops);
            }
            apply_all(&mut c.synced, &ops);
        }
        Update::Replace(np) => {
            if let Some(p) = project.as_mut() {
                let blocks = std::mem::take(&mut p.id_blocks);
                let next_id = p.next_id;
                *p = *np;
                p.id_blocks = blocks;
                p.next_id = next_id;
                c.synced = p.clone();
            }
        }
    }
}

impl UmlApp {
    /// The name others see.
    fn session_name(&self) -> String {
        let n = self.settings.session_name.trim();
        if !n.is_empty() {
            return n.to_string();
        }
        std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_else(|_| "User".into())
    }

    /// The colour others see this window in: the chosen one, else one picked from the name.
    fn session_color(&self, name: &str) -> [u8; 3] {
        self.settings.session_color.unwrap_or_else(|| {
            let h = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
            PEER_COLORS[h as usize % PEER_COLORS.len()]
        })
    }

    pub(super) fn in_session(&self) -> bool {
        self.collab.is_some()
    }

    pub(super) fn open_host_dialog(&mut self) {
        self.collab_dlg = Some(CollabDlg::Host { name: self.session_name(), port: self.settings.session_port.to_string(), error: None });
    }

    pub(super) fn open_join_dialog(&mut self) {
        self.collab_dlg = Some(CollabDlg::Join { name: self.session_name(), addr: self.settings.session_addr.clone(), code: String::new(), error: None, connecting: None });
    }

    fn start_hosting(&mut self, ctx: &egui::Context, name: &str, port: u16) -> Result<(), String> {
        let color = self.session_color(name);
        let Some(p) = self.project.as_mut() else { return Err("No project is open.".into()) };
        let (host, ids) = Host::start(p, port, name, color, ctx.clone())?;
        p.id_blocks = ids;
        let replica = Replica::new(HOST_PEER, p.clone(), 0);
        let synced = p.clone();
        let peers = host.peers();
        let (code, port) = (host.code.clone(), host.port);
        let mut c = Collab::new(Session::Host(host), replica, synced, peers);
        c.code = code;
        c.port = port;
        self.collab = Some(c);
        // Undo in a session takes back only this window's changes (`collab_undo`).
        self.undo.clear();
        self.redo.clear();
        self.status = format!("{}: {port}", self.t("Hosting a shared session, port"));
        Ok(())
    }

    fn joined(&mut self, client: Client, w: Welcome, addr: String, code: String) {
        self.leave_session();
        let Some(mut snapshot) = w.snapshot else {
            self.status = self.t("The host sent no project.").to_string();
            return;
        };
        let mut replica = Replica::new(w.peer, snapshot.clone(), w.seq);
        for b in &w.missed {
            if let Update::Apply(ops) = replica.remote(b) {
                apply_all(&mut snapshot, &ops);
            }
        }
        snapshot.id_blocks = w.ids;
        let first = snapshot.diagrams.first().map(|d| d.id);
        let mut c = Collab::new(Session::Guest(client), replica, snapshot.clone(), w.peers);
        c.addr = addr;
        c.code = code;
        self.project = Some(snapshot);
        self.path = None;
        self.file_lock = None;
        self.dirty = false;
        self.tabs.clear();
        self.active = None;
        self.views.clear();
        self.current_folder = None;
        self.undo.clear();
        self.redo.clear();
        self.clear_selection();
        self.editing = None;
        if let Some(id) = first {
            self.open_diagram(id);
        }
        self.fonts.request_refresh();
        let host = c.peers.iter().find(|p| p.peer == HOST_PEER).map(|p| p.name.clone()).unwrap_or_default();
        self.collab = Some(c);
        self.status = format!("{}: {host}", self.t("Joined the shared session. Host"));
    }

    /// Leave (or, hosting, end) the session. A guest keeps the project as an unsaved copy.
    pub(super) fn leave_session(&mut self) {
        let Some(c) = self.collab.take() else { return };
        // The session's undo steps do not carry over; older snapshots would undo others' work.
        self.undo.clear();
        self.redo.clear();
        if !c.hosting() {
            self.path = None;
            self.file_lock = None;
            self.dirty = true;
        }
        if let Some(p) = self.project.as_mut() {
            p.id_blocks.clear();
            // Past every id handed out in the session.
            p.repair_ids();
        }
        self.status = self.t(if c.hosting() { "Shared session ended." } else { "Left the shared session; the project stays open as an unsaved copy." }).to_string();
    }

    /// The id counter to save with a hosted project: past every id handed out to anyone.
    pub(super) fn session_next_id(&self) -> Option<u64> {
        match &self.collab.as_ref()?.session {
            Session::Host(h) => Some(h.next_id()),
            Session::Guest(_) => None,
        }
    }

    /// Once per frame: send this window's edits and take in everyone else's.
    pub(super) fn collab_frame(&mut self, ctx: &egui::Context) {
        let dragging = !matches!(self.drag, Drag::None);
        let gen = self.checkpoints;
        let Some(c) = self.collab.as_mut() else { return };

        // Joining again after the connection broke.
        let mut rejoined = None;
        let mut gave_up = None;
        if let Some((rx, _)) = &c.reconnect {
            match rx.try_recv() {
                Ok(Ok(x)) => rejoined = Some(x),
                Ok(Err(e)) => gave_up = Some(e.to_string()),
                Err(TryRecvError::Disconnected) => gave_up = Some(String::new()),
                Err(TryRecvError::Empty) => {}
            }
        }

        // Others' changes wait while a drag is under way, so it never loses what it holds.
        let mut events = Vec::new();
        if !dragging && c.reconnect.is_none() {
            while let Some(e) = c.session.try_recv() {
                events.push(e);
            }
        }

        if let Some(p) = self.project.as_ref() {
            // Unsent edits go first: others' ops are laid under them.
            if !events.is_empty() || rejoined.is_some() || c.last_send.elapsed() >= SEND_EVERY {
                c.send_local(p, Record::Edit(gen, dragging));
            } else {
                ctx.request_repaint_after(SEND_EVERY);
            }
            if c.reconnect.is_none() {
                // Where this window is: the open diagram, the pointer and the selection.
                let mut selection = self.sel_shapes.clone();
                selection.extend(&self.sel_conns);
                let here = Presence { peer: c.me(), diagram: self.active, cursor: self.pointer_diag.map(|(x, y)| ((x * 2.0).round() / 2.0, (y * 2.0).round() / 2.0)), selection };
                if here != c.sent_presence {
                    if c.presence_at.elapsed() >= SEND_EVERY {
                        c.session.presence(here.clone());
                        c.sent_presence = here;
                        c.presence_at = Instant::now();
                    } else {
                        ctx.request_repaint_after(SEND_EVERY);
                    }
                }
                if p.ids_left() < ID_BLOCK / 2 && !c.ids_asked {
                    c.session.request_ids();
                    c.ids_asked = true;
                }
            }
        }

        let mut touched: HashSet<u64> = HashSet::new();
        let mut project_changed = false;
        let mut lost = None;
        let mut ended = false;
        let mut news = Vec::new();
        for e in events {
            match e {
                Event::Batch(b) => {
                    if b.author != c.replica.me {
                        for op in &b.ops {
                            match diagram_of(op) {
                                Some(d) => {
                                    touched.insert(d);
                                }
                                None => project_changed = true,
                            }
                        }
                    }
                    let u = c.replica.remote(&b);
                    show_update(&mut self.project, c, u);
                }
                Event::Presence(pr) => {
                    c.presence.insert(pr.peer, pr);
                }
                Event::PeerJoined(info) => {
                    news.push((info.name.clone(), true));
                    // Tell the newcomer where this window is.
                    c.sent_presence = Presence::default();
                    c.peers.retain(|x| x.peer != info.peer);
                    c.peers.push(info);
                }
                Event::PeerLeft(id) => {
                    if let Some(i) = c.peers.iter().position(|x| x.peer == id) {
                        news.push((c.peers.remove(i).name, false));
                    }
                    c.presence.remove(&id);
                }
                Event::Ids(r) => {
                    if let Some(p) = self.project.as_mut() {
                        p.id_blocks.push(r);
                    }
                    c.ids_asked = false;
                }
                Event::Lost(reason) => lost = Some(reason),
                Event::Ended => ended = true,
            }
        }

        // Back in the session: catch up, then send what was made meanwhile.
        if let Some((client, w)) = rejoined {
            c.reconnect = None;
            c.replica.me = w.peer;
            c.session = Session::Guest(client);
            match w.snapshot {
                Some(snap) => {
                    let shown = c.replica.reset(snap, w.seq);
                    show_update(&mut self.project, c, Update::Replace(Box::new(shown)));
                    if let Some(p) = self.project.as_ref() {
                        touched.extend(p.diagrams.iter().map(|d| d.id));
                    }
                    project_changed = true;
                }
                None => {
                    for b in &w.missed {
                        if b.author != c.replica.me {
                            touched.extend(b.ops.iter().filter_map(diagram_of));
                            project_changed = true;
                        }
                        let u = c.replica.remote(b);
                        show_update(&mut self.project, c, u);
                    }
                }
            }
            if let Some(p) = self.project.as_mut() {
                p.id_blocks.extend(w.ids);
            }
            c.ids_asked = false;
            c.peers = w.peers;
            c.presence.clear();
            c.sent_presence = Presence::default();
            for (local, ops) in c.replica.unconfirmed() {
                c.session.submit(*local, ops.clone());
            }
            self.status = tr(self.settings.language, "Joined the shared session again.").to_string();
        }

        let hosting = c.hosting();
        if hosting {
            if !touched.is_empty() || project_changed {
                self.dirty = true;
            }
        } else {
            // A guest's edits are kept by the host.
            self.dirty = false;
        }
        let autosave = hosting && self.settings.session_autosave && self.dirty && self.path.is_some() && c.saved_at.elapsed() >= AUTOSAVE_EVERY;
        if autosave {
            c.saved_at = Instant::now();
        }
        if let Some(reason) = lost {
            if !hosting {
                self.start_reconnect(ctx);
                self.status = format!("{reason} {}", self.t("Joining again..."));
            }
        }
        for (name, joined) in news {
            self.status = format!("{name} {}", self.t(if joined { "joined the session." } else { "left the session." }));
        }
        if !touched.is_empty() || project_changed {
            self.after_remote(&touched);
        }
        if let Some(reason) = gave_up {
            self.leave_session();
            self.status = format!("{} {reason} {}", self.t("Could not join the session again."), self.t("The project stays open as an unsaved copy."));
        }
        if ended {
            self.leave_session();
            self.status = format!("{} {}", self.t("The host ended the session."), self.t("The project stays open as an unsaved copy."));
        }
        if autosave {
            if let Some(path) = self.path.clone() {
                self.save_to(path);
            }
        }
    }

    /// Keep trying to join the session again, in the background, with what this window has.
    fn start_reconnect(&mut self, ctx: &egui::Context) {
        let Some(c) = self.collab.as_mut() else { return };
        let Session::Guest(client) = &c.session else { return };
        let resume = Resume { session: client.session.clone(), peer: c.replica.me, seq: c.replica.seq };
        let me = c.peers.iter().find(|p| p.peer == c.replica.me).cloned().unwrap_or(PeerInfo { peer: c.replica.me, name: "Guest".into(), color: PEER_COLORS[0] });
        let (addr, code, ctx) = (c.addr.clone(), c.code.clone(), ctx.clone());
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let until = Instant::now() + RECONNECT_FOR;
            loop {
                let r = Client::connect(&addr, &code, &me.name, me.color, Some(resume.clone()), ctx.clone());
                let done = match &r {
                    Ok(_) | Err(JoinError::Denied(_)) => true,
                    Err(JoinError::Failed(_)) => Instant::now() >= until,
                };
                if done {
                    let _ = tx.send(r);
                    ctx.request_repaint();
                    break;
                }
                std::thread::sleep(RECONNECT_EVERY);
            }
        });
        c.reconnect = Some((rx, Instant::now()));
        c.presence.clear();
    }

    pub(super) fn can_undo(&self) -> bool {
        match &self.collab {
            Some(c) => !c.undo_steps.is_empty(),
            None => !self.undo.is_empty(),
        }
    }

    pub(super) fn can_redo(&self) -> bool {
        match &self.collab {
            Some(c) => !c.redo_steps.is_empty(),
            None => !self.redo.is_empty(),
        }
    }

    /// Undo in a session: take back this window's last change, leaving others' alone.
    pub(super) fn collab_undo(&mut self, redo: bool) {
        let gen = self.checkpoints;
        let (Some(c), Some(p)) = (self.collab.as_mut(), self.project.as_mut()) else { return };
        // What is still unsent belongs to the change being taken back.
        c.send_local(p, Record::Edit(gen, false));
        loop {
            let step = if redo { c.redo_steps.pop() } else { c.undo_steps.pop() };
            let Some(step) = step else { break };
            let ops = undo_ops(p, &step.parts);
            if ops.is_empty() {
                // Everything it changed was changed again by others since.
                continue;
            }
            apply_all(p, &ops);
            c.send_local(p, if redo { Record::Redo } else { Record::Undo });
            break;
        }
        let touched: HashSet<u64> = HashSet::new();
        self.after_remote(&touched);
        self.prop_session = None;
    }

    /// Others changed the project: let go of what no longer exists.
    fn after_remote(&mut self, touched: &HashSet<u64>) {
        let Some(p) = self.project.as_ref() else { return };
        // Undo restores a whole diagram as it was: never over others' newer changes.
        self.undo.retain(|(d, _)| !touched.contains(d));
        self.redo.retain(|(d, _)| !touched.contains(d));
        self.tabs.retain(|t| p.diagram(*t).is_some());
        if self.current_folder.is_some_and(|f| p.folder(f).is_none()) {
            self.current_folder = None;
        }
        if self.active.is_some_and(|a| p.diagram(a).is_none()) {
            self.active = self.tabs.last().copied();
            self.clear_selection();
            self.editing = None;
            return;
        }
        let Some(d) = self.active.and_then(|a| p.diagram(a)) else { return };
        let shape = |id: u64| d.shape(id).is_some();
        let conn = |id: u64| d.connectors.iter().any(|c| c.id == id);
        self.sel_shapes.retain(|id| shape(*id));
        self.sel_conns.retain(|id| conn(*id));
        if self.editing.as_ref().is_some_and(|e| match e.target {
            EditTarget::Shape(id) => !shape(id),
            EditTarget::Conn(id) => !conn(id),
        }) {
            self.editing = None;
        }
        if self.sel_bar.is_some_and(|b| !shape(b.0)) {
            self.sel_bar = None;
        }
        if self.seq_menu.is_some_and(|m| !shape(m.0)) {
            self.seq_menu = None;
        }
        if self.alt_menu.is_some_and(|m| !shape(m.0)) {
            self.alt_menu = None;
        }
        if self.lane_menu.is_some_and(|m| !shape(m.0)) {
            self.lane_menu = None;
        }
    }

    /// People of the session (not this window) looking at a diagram: their colour and name.
    pub(super) fn peers_in(&self, diagram: u64) -> Vec<(Color32, String)> {
        let Some(c) = self.collab.as_ref() else { return Vec::new() };
        c.peers.iter().filter(|p| p.peer != c.me() && c.presence.get(&p.peer).is_some_and(|pr| pr.diagram == Some(diagram))).map(|p| (color32(p.color), p.name.clone())).collect()
    }

    /// Others' selections and pointers on the open diagram. `paths`: every line's path on
    /// screen.
    pub(super) fn draw_peers(&self, painter: &egui::Painter, cam: &Cam, d: &Diagram, paths: &[(u64, Vec<Pos2>)]) {
        let Some(c) = self.collab.as_ref() else { return };
        for pr in c.presence.values() {
            if pr.peer == c.me() || pr.diagram != Some(d.id) {
                continue;
            }
            let Some(info) = c.peers.iter().find(|p| p.peer == pr.peer) else { continue };
            let color = color32(info.color);
            let mut tag_at = None;
            for id in &pr.selection {
                if let Some(s) = d.shape(*id) {
                    let r = cam.rect(s).expand(4.0);
                    painter.rect_stroke(r, 2.0, Stroke::new(2.0_f32, color), StrokeKind::Outside);
                    tag_at.get_or_insert(r.left_top());
                } else if let Some((_, pts)) = paths.iter().find(|(cid, _)| cid == id) {
                    painter.add(egui::Shape::line(pts.clone(), Stroke::new(6.0_f32, color.gamma_multiply(0.45))));
                    if let Some(first) = pts.first() {
                        tag_at.get_or_insert(*first);
                    }
                }
            }
            match pr.cursor {
                Some((x, y)) => {
                    let p = cam.pt(x, y);
                    let arrow = vec![p, p + Vec2::new(0.0, 16.0), p + Vec2::new(11.0, 11.0)];
                    painter.add(egui::Shape::convex_polygon(arrow, color, Stroke::new(1.0_f32, Color32::WHITE)));
                    name_tag(painter, p + Vec2::new(10.0, 14.0), &info.name, color);
                }
                // Pointer elsewhere: the name goes on the selection.
                None => {
                    if let Some(at) = tag_at {
                        name_tag(painter, at - Vec2::new(0.0, 18.0), &info.name, color);
                    }
                }
            }
        }
    }

    /// The status bar's session button: who is here; a click shows the session.
    pub(super) fn collab_badge(&mut self, ui: &mut egui::Ui) {
        let Some(c) = self.collab.as_ref() else { return };
        let label = if c.reconnecting() { format!("● {}", self.t("Joining again...")) } else { format!("● {} · {}", self.t(if c.hosting() { "Hosting" } else { "Shared" }), c.peers.len()) };
        let color = color32(c.peers.iter().find(|p| p.peer == c.me()).map(|p| p.color).unwrap_or([40, 160, 80]));
        if ui.add(egui::Button::new(egui::RichText::new(label).color(color)).frame(false)).on_hover_text(self.t("Shared session: who is here, the address and the invitation code")).clicked() {
            self.collab_dlg = Some(CollabDlg::Info);
        }
        ui.separator();
    }

    pub(super) fn collab_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dlg) = self.collab_dlg.take() else { return };
        let lang = self.settings.language;
        let t = |s: &'static str| tr(lang, s);
        let mut keep = !esc_cancels(ctx);
        match &mut dlg {
            CollabDlg::Host { name, port, error } => {
                let mut start = false;
                egui::Window::new(t("Host Shared Session")).id(egui::Id::new("collab_host")).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    modal_dialog(ui);
                    ui.set_width(380.0);
                    ui.label(t("Others on your network can join this project and edit it with you at the same time. Your window keeps the project file: save it as usual."));
                    ui.add_space(6.0);
                    egui::Grid::new("collab_host_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                        ui.label(t("Your name"));
                        ui.add(egui::TextEdit::singleline(name).desired_width(200.0));
                        ui.end_row();
                        ui.label(t("Port"));
                        ui.add(egui::TextEdit::singleline(port).desired_width(80.0));
                        ui.end_row();
                    });
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(t("Sessions are not encrypted: use them only on a network you trust (an office network or a VPN).")).small().weak());
                    if let Some(e) = error {
                        ui.colored_label(ui.visuals().error_fg_color, e.as_str());
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(t("Start")).clicked() {
                            start = true;
                        }
                        if ui.button(t("Cancel")).clicked() {
                            keep = false;
                        }
                    });
                });
                if start {
                    match port.trim().parse::<u16>() {
                        Ok(p) if p > 0 => {
                            let n = name.trim().to_string();
                            match self.start_hosting(ctx, if n.is_empty() { "Host" } else { &n }, p) {
                                Ok(()) => {
                                    self.settings.session_name = n;
                                    self.settings.session_port = p;
                                    self.settings.save();
                                    dlg = CollabDlg::Info;
                                }
                                Err(e) => *error = Some(format!("{}: {e}", t("Could not start the session"))),
                            }
                        }
                        _ => *error = Some(t("The port must be a number from 1 to 65535.").to_string()),
                    }
                }
            }
            CollabDlg::Join { name, addr, code, error, connecting } => {
                let mut join = false;
                let busy = connecting.is_some();
                let dirty = self.dirty && self.project.is_some();
                egui::Window::new(t("Join Shared Session")).id(egui::Id::new("collab_join")).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    modal_dialog(ui);
                    ui.set_width(380.0);
                    ui.label(t("Join a project someone else is hosting and edit it together. Ask the host for the address and the invitation code shown in their session window."));
                    ui.add_space(6.0);
                    ui.add_enabled_ui(!busy, |ui| {
                        egui::Grid::new("collab_join_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                            ui.label(t("Your name"));
                            ui.add(egui::TextEdit::singleline(name).desired_width(200.0));
                            ui.end_row();
                            ui.label(t("Address"));
                            ui.add(egui::TextEdit::singleline(addr).desired_width(200.0).hint_text("192.168.0.10:7341"));
                            ui.end_row();
                            ui.label(t("Invitation code"));
                            ui.add(egui::TextEdit::singleline(code).desired_width(200.0).hint_text("ABCDE-FGHJK"));
                            ui.end_row();
                        });
                    });
                    if dirty {
                        ui.add_space(4.0);
                        ui.colored_label(ui.visuals().warn_fg_color, t("The open project has unsaved changes. Joining closes it without saving."));
                    }
                    if let Some(e) = error {
                        ui.colored_label(ui.visuals().error_fg_color, e.as_str());
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if busy {
                            ui.spinner();
                            ui.label(t("Connecting..."));
                        } else if ui.add_enabled(!addr.trim().is_empty() && !code.trim().is_empty(), egui::Button::new(t("Join"))).clicked() {
                            join = true;
                        }
                        if ui.button(t("Cancel")).clicked() {
                            keep = false;
                        }
                    });
                });
                if join {
                    let n = name.trim().to_string();
                    let shown = if n.is_empty() { "Guest".to_string() } else { n.clone() };
                    let color = self.session_color(&shown);
                    let (a, k, c2) = (addr.trim().to_string(), code.clone(), ctx.clone());
                    let (tx, rx) = channel();
                    std::thread::spawn(move || {
                        let _ = tx.send(Client::connect(&a, &k, &shown, color, None, c2.clone()));
                        c2.request_repaint();
                    });
                    *connecting = Some(rx);
                    *error = None;
                    self.settings.session_name = n;
                    self.settings.session_addr = addr.trim().to_string();
                    self.settings.save();
                }
                let result = connecting.as_ref().map(|rx| rx.try_recv());
                match result {
                    Some(Ok(Ok((client, welcome)))) => {
                        let a = addr.trim().to_string();
                        let k = code.clone();
                        self.joined(client, welcome, a, k);
                        dlg = CollabDlg::Info;
                    }
                    Some(Ok(Err(e))) => {
                        *connecting = None;
                        // the host's reason, in this window's language when known
                        *error = Some(tr(lang, &e.to_string()).to_string());
                    }
                    Some(Err(TryRecvError::Disconnected)) => {
                        *connecting = None;
                        *error = Some(t("Could not connect.").to_string());
                    }
                    _ => {}
                }
            }
            CollabDlg::Info => {
                let Some(c) = self.collab.as_ref() else { return };
                let mut leave = false;
                let mut copy = None;
                let has_file = self.path.is_some();
                let mut autosave = self.settings.session_autosave;
                egui::Window::new(t("Shared Session")).id(egui::Id::new("collab_info")).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    ui.set_width(380.0);
                    if c.hosting() {
                        ui.label(t("You are hosting this project. Give others the address and the invitation code; they join with Project > Shared Session > Join Session."));
                        ui.add_space(6.0);
                        let addr = match local_ip() {
                            Some(ip) => format!("{ip}:{}", c.port),
                            None => format!("<{}>:{}", t("this computer's address"), c.port),
                        };
                        egui::Grid::new("collab_info_grid").num_columns(3).spacing([8.0, 6.0]).show(ui, |ui| {
                            ui.label(t("Address"));
                            ui.monospace(&addr);
                            if ui.small_button(t("Copy")).clicked() {
                                copy = Some(addr.clone());
                            }
                            ui.end_row();
                            ui.label(t("Invitation code"));
                            let code = show_code(&c.code);
                            ui.monospace(&code);
                            if ui.small_button(t("Copy")).clicked() {
                                copy = Some(code);
                            }
                            ui.end_row();
                        });
                    } else {
                        ui.label(format!("{}: {}", t("You joined the session at"), c.addr));
                        if c.reconnecting() {
                            ui.colored_label(ui.visuals().warn_fg_color, t("The connection to the host broke. Joining again... Your changes are kept and sent once back."));
                        }
                    }
                    ui.add_space(8.0);
                    ui.strong(t("People in the session"));
                    for p in &c.peers {
                        ui.horizontal(|ui| {
                            ui.colored_label(color32(p.color), "●");
                            let mut s = p.name.clone();
                            if p.peer == c.me() {
                                s += &format!(" ({})", t("you"));
                            }
                            if p.peer == HOST_PEER {
                                s += &format!(" ({})", t("host"));
                            }
                            ui.label(s);
                        });
                    }
                    if c.hosting() {
                        ui.add_space(8.0);
                        ui.add_enabled(has_file, egui::Checkbox::new(&mut autosave, t("Save the project automatically every minute")));
                        if !has_file {
                            ui.label(egui::RichText::new(t("Save the project once to save it automatically.")).small().weak());
                        }
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(t(if c.hosting() { "End Session" } else { "Leave Session" })).clicked() {
                            leave = true;
                        }
                        if ui.button(t("Close")).clicked() {
                            keep = false;
                        }
                    });
                });
                if let Some(text) = copy {
                    ctx.copy_text(text);
                }
                if autosave != self.settings.session_autosave {
                    self.settings.session_autosave = autosave;
                    self.settings.save();
                }
                if leave {
                    self.leave_session();
                    keep = false;
                }
            }
        }
        if keep {
            self.collab_dlg = Some(dlg);
        }
    }
}
