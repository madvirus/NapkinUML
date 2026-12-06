//! Hosting a session: listen for guests, check their invitation code, put every submitted op
//! in one order and send it to everyone, the host's own window included.

use super::ops::{apply_all, dangling, Op};
use super::proto::{self, read_msg, write_msg, Batch, Msg, PeerInfo, Presence, Resume, HOST_PEER, PROTOCOL, SYSTEM_PEER};
use super::{event, writer, Event};
use crate::model::Project;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::IpAddr;
use std::time::Instant;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

/// Ids handed out at a time.
pub const ID_BLOCK: u64 = 10_000;
/// Batches kept for guests that reconnect; one further behind gets a snapshot.
const LOG_KEEP: usize = 5_000;
/// Wrong invitation codes from one address before it must wait `LOCKOUT`.
pub const MAX_FAILS: u32 = 5;
const LOCKOUT: Duration = Duration::from_secs(60);
/// How long a guest has to introduce itself.
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);

/// Where messages for a peer go.
enum Out {
    /// A guest's connection, through its writer thread.
    Net(Sender<Msg>),
    /// The host's own window.
    Local(Sender<Event>, egui::Context),
}

impl Out {
    fn send(&self, m: Msg) {
        match self {
            Out::Net(tx) => {
                let _ = tx.send(m);
            }
            Out::Local(tx, ctx) => {
                if let Some(e) = event(m) {
                    let _ = tx.send(e);
                    ctx.request_repaint();
                }
            }
        }
    }
}

struct Peer {
    info: PeerInfo,
    out: Out,
    /// Which connection this is, so a dropped old connection of a peer that came back does not
    /// remove the new one.
    conn: u64,
}

/// The session's state, shared by the connection threads and the host's window.
struct Hub {
    /// The project as the session's order makes it.
    project: Project,
    seq: u64,
    log: VecDeque<Batch>,
    peers: BTreeMap<u32, Peer>,
    next_peer: u32,
    next_conn: u64,
    code: String,
    session: String,
    /// Wrong codes per address: how many, and when the first of them came.
    fails: HashMap<IpAddr, (u32, Instant)>,
}

impl Hub {
    fn locked_out(&mut self, ip: IpAddr) -> bool {
        match self.fails.get(&ip) {
            Some((_, since)) if since.elapsed() >= LOCKOUT => {
                self.fails.remove(&ip);
                false
            }
            Some((n, _)) => *n >= MAX_FAILS,
            None => false,
        }
    }

    fn failed(&mut self, ip: IpAddr) {
        let e = self.fails.entry(ip).or_insert((0, Instant::now()));
        if e.1.elapsed() >= LOCKOUT {
            *e = (0, Instant::now());
        }
        e.0 += 1;
    }

    fn broadcast(&self, m: &Msg, except: Option<u32>) {
        for (id, p) in &self.peers {
            if Some(*id) != except {
                p.out.send(m.clone());
            }
        }
    }

    fn push(&mut self, author: u32, local: u64, ops: Vec<Op>) {
        self.seq += 1;
        let b = Batch { seq: self.seq, author, local, ops };
        self.log.push_back(b.clone());
        if self.log.len() > LOG_KEEP {
            self.log.pop_front();
        }
        self.broadcast(&Msg::Batch(b), None);
    }

    fn submit(&mut self, author: u32, local: u64, ops: Vec<Op>) {
        apply_all(&mut self.project, &ops);
        self.push(author, local, ops);
        let fix = dangling(&self.project);
        if !fix.is_empty() {
            apply_all(&mut self.project, &fix);
            self.push(SYSTEM_PEER, 0, fix);
        }
    }

    fn grant(&mut self) -> Range<u64> {
        self.project.grant_ids(ID_BLOCK)
    }

    fn infos(&self) -> Vec<PeerInfo> {
        self.peers.values().map(|p| p.info.clone()).collect()
    }

    /// Batches after `seq`, if the log still has them all.
    fn since(&self, seq: u64) -> Option<Vec<Batch>> {
        if seq > self.seq {
            return None;
        }
        if seq == self.seq {
            return Some(Vec::new());
        }
        let first = self.log.front()?.seq;
        (first <= seq + 1).then(|| self.log.iter().filter(|b| b.seq > seq).cloned().collect())
    }
}

fn lock(hub: &Mutex<Hub>) -> MutexGuard<'_, Hub> {
    hub.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Host {
    pub port: u16,
    /// The invitation code guests type.
    pub code: String,
    pub session: String,
    hub: Arc<Mutex<Hub>>,
    rx: Receiver<Event>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Host {
    /// Host `project` on `port` (0 = any free port) of every network interface. Returns the
    /// host and the ids the host's window should use (`Project::id_blocks`).
    pub fn start(project: &Project, port: u16, name: &str, color: [u8; 3], ctx: egui::Context) -> Result<(Host, Vec<Range<u64>>), String> {
        let listener = TcpListener::bind(("0.0.0.0", port)).map_err(|e| format!("port {port}: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;

        let mut project = project.clone();
        project.id_blocks.clear();
        project.repair_ids();
        let (tx, rx) = channel();
        let code = proto::new_code();
        let session = proto::random_hex(2);
        let mut hub = Hub { project, seq: 0, log: VecDeque::new(), peers: BTreeMap::new(), next_peer: 1, next_conn: 1, code: code.clone(), session: session.clone(), fails: HashMap::new() };
        let ids = vec![hub.grant(), hub.grant()];
        hub.peers.insert(HOST_PEER, Peer { info: PeerInfo { peer: HOST_PEER, name: name.to_string(), color }, out: Out::Local(tx, ctx), conn: 0 });
        let hub = Arc::new(Mutex::new(hub));

        let stop = Arc::new(AtomicBool::new(false));
        let (flag, h) = (stop.clone(), hub.clone());
        let thread = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let h = h.clone();
                        std::thread::spawn(move || serve(stream, &h));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                    Err(_) => std::thread::sleep(Duration::from_millis(200)),
                }
            }
        });
        Ok((Host { port, code, session, hub, rx, stop, thread: Some(thread) }, ids))
    }

    pub fn submit(&self, local: u64, ops: Vec<Op>) {
        lock(&self.hub).submit(HOST_PEER, local, ops);
    }

    pub fn presence(&self, mut p: Presence) {
        p.peer = HOST_PEER;
        lock(&self.hub).broadcast(&Msg::Presence(p), Some(HOST_PEER));
    }

    pub fn request_ids(&self) {
        let mut hub = lock(&self.hub);
        let ids = hub.grant();
        if let Some(p) = hub.peers.get(&HOST_PEER) {
            p.out.send(Msg::IdGrant { ids });
        }
    }

    pub fn try_recv(&self) -> Option<Event> {
        self.rx.try_recv().ok()
    }

    /// Everyone in the session, the host first.
    pub fn peers(&self) -> Vec<PeerInfo> {
        lock(&self.hub).infos()
    }

    /// The id counter past every id handed out in the session.
    pub fn next_id(&self) -> u64 {
        lock(&self.hub).project.next_id
    }

    /// The last batch number.
    pub fn seq(&self) -> u64 {
        lock(&self.hub).seq
    }

    /// The project as the session's order makes it, with the id counter past every id handed
    /// out (what the host saves).
    pub fn project(&self) -> Project {
        lock(&self.hub).project.clone()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let mut hub = lock(&self.hub);
        hub.broadcast(&Msg::Bye, Some(HOST_PEER));
        // Closing the queues lets each writer send what is queued, then close its connection.
        hub.peers.clear();
    }
}

/// One guest's connection, from its introduction to its leaving.
fn serve(stream: TcpStream, hub: &Mutex<Hub>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(HELLO_TIMEOUT));
    let Ok(mut reader) = stream.try_clone() else { return };
    let mut w = &stream;

    let ip = stream.peer_addr().map(|a| a.ip()).unwrap_or(IpAddr::from([0, 0, 0, 0]));
    if lock(hub).locked_out(ip) {
        let _ = write_msg(&mut w, &Msg::Denied { reason: "Too many wrong invitation codes. Try again in a minute.".into() });
        return;
    }
    let nonce = proto::random_hex(2);
    let session = lock(hub).session.clone();
    if write_msg(&mut w, &Msg::Challenge { nonce: nonce.clone(), session: session.clone() }).is_err() {
        return;
    }
    let (name, color, resume) = match read_msg(&mut reader) {
        Ok(Msg::Hello { protocol, name, color, proof, resume }) => {
            let deny = if protocol != PROTOCOL {
                Some(format!("The host uses a different version of NapkinUML (session protocol {PROTOCOL}, yours {protocol})."))
            } else if !proto::same(&proof, &proto::proof(&nonce, &session, &lock(hub).code)) {
                lock(hub).failed(ip);
                // slows down guessing
                std::thread::sleep(Duration::from_millis(300));
                Some("Wrong invitation code.".to_string())
            } else {
                None
            };
            if let Some(reason) = deny {
                let _ = write_msg(&mut w, &Msg::Denied { reason });
                return;
            }
            lock(hub).fails.remove(&ip);
            (name.chars().take(40).collect::<String>(), color, resume)
        }
        _ => return,
    };

    let (tx, rx) = channel();
    let Ok(wstream) = stream.try_clone() else { return };
    std::thread::spawn(move || writer(wstream, rx));

    let (peer, conn) = {
        let mut h = lock(hub);
        let back = resume.as_ref().filter(|r: &&Resume| r.session == h.session && r.peer != HOST_PEER && r.peer < h.next_peer && !h.peers.contains_key(&r.peer));
        let peer = match back {
            Some(r) => r.peer,
            None => {
                h.next_peer += 1;
                h.next_peer - 1
            }
        };
        let missed = back.and_then(|r| h.since(r.seq));
        let snapshot = missed.is_none().then(|| Box::new(h.project.clone()));
        let ids = vec![h.grant(), h.grant()];
        let info = PeerInfo { peer, name, color };
        // Everyone, the newcomer included.
        let mut peers = h.infos();
        peers.push(info.clone());
        let _ = tx.send(Msg::Welcome { peer, session: h.session.clone(), seq: h.seq, snapshot, missed: missed.unwrap_or_default(), ids, peers });
        h.broadcast(&Msg::PeerJoined(info.clone()), None);
        let conn = h.next_conn;
        h.next_conn += 1;
        h.peers.insert(peer, Peer { info, out: Out::Net(tx), conn });
        (peer, conn)
    };

    let _ = reader.set_read_timeout(None);
    loop {
        match read_msg(&mut reader) {
            Ok(Msg::Submit { local, ops }) => lock(hub).submit(peer, local, ops),
            Ok(Msg::Presence(mut p)) => {
                p.peer = peer;
                lock(hub).broadcast(&Msg::Presence(p), Some(peer));
            }
            Ok(Msg::IdRequest) => {
                let mut h = lock(hub);
                let ids = h.grant();
                if let Some(p) = h.peers.get(&peer) {
                    p.out.send(Msg::IdGrant { ids });
                }
            }
            Ok(Msg::Bye) | Err(_) => break,
            Ok(_) => {}
        }
    }

    let mut h = lock(hub);
    if h.peers.get(&peer).is_some_and(|p| p.conn == conn) {
        h.peers.remove(&peer);
        h.broadcast(&Msg::PeerLeft { peer }, None);
    }
    drop(h);
    let _ = stream.shutdown(Shutdown::Both);
}
