//! Joining a session someone else hosts.

use super::ops::Op;
use super::proto::{self, read_msg, write_msg, Batch, Msg, PeerInfo, Presence, Resume, PROTOCOL};
use super::{event, writer, Event};
use crate::model::Project;
use std::net::{TcpStream, ToSocketAddrs};
use std::ops::Range;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const WELCOME_TIMEOUT: Duration = Duration::from_secs(30);

/// What the host sent a guest on joining.
#[derive(Debug)]
pub struct Welcome {
    pub peer: u32,
    pub session: String,
    pub seq: u64,
    /// The whole project, or None when resuming with `missed` instead.
    pub snapshot: Option<Project>,
    pub missed: Vec<Batch>,
    pub ids: Vec<Range<u64>>,
    /// Everyone already in the session, the host included.
    pub peers: Vec<PeerInfo>,
}

/// Why joining failed.
#[derive(Debug, Clone, PartialEq)]
pub enum JoinError {
    /// The host refused (wrong code, another version...): trying again will not help.
    Denied(String),
    /// The host could not be reached or the connection broke.
    Failed(String),
}

impl std::fmt::Display for JoinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JoinError::Denied(s) | JoinError::Failed(s) => f.write_str(s),
        }
    }
}

pub struct Client {
    pub peer: u32,
    pub session: String,
    tx: Sender<Msg>,
    rx: Receiver<Event>,
    stream: TcpStream,
}

impl Client {
    /// Join the session at `addr` ("host:port"; the default port when none is given).
    pub fn connect(addr: &str, code: &str, name: &str, color: [u8; 3], resume: Option<Resume>, ctx: egui::Context) -> Result<(Client, Welcome), JoinError> {
        use JoinError::{Denied, Failed};
        let addr = addr.trim();
        let with_port = if addr.rsplit_once(':').is_some_and(|(_, p)| p.parse::<u16>().is_ok()) && !addr.ends_with(']') { addr.to_string() } else { format!("{addr}:{}", super::DEFAULT_PORT) };
        let target = with_port.to_socket_addrs().map_err(|e| Failed(format!("{addr}: {e}")))?.next().ok_or_else(|| Failed(format!("{addr}: no address")))?;
        let stream = TcpStream::connect_timeout(&target, CONNECT_TIMEOUT).map_err(|e| Failed(format!("{addr}: {e}")))?;
        let _ = stream.set_nodelay(true);
        stream.set_read_timeout(Some(WELCOME_TIMEOUT)).map_err(|e| Failed(e.to_string()))?;
        let mut reader = stream.try_clone().map_err(|e| Failed(e.to_string()))?;
        let mut w = &stream;

        let (nonce, session) = match read_msg(&mut reader) {
            Ok(Msg::Challenge { nonce, session }) => (nonce, session),
            Ok(Msg::Denied { reason }) => return Err(Denied(reason)),
            Ok(_) => return Err(Denied("The other side is not a NapkinUML session.".into())),
            Err(e) => return Err(Failed(format!("{addr}: {e}"))),
        };
        let proof = proto::proof(&nonce, &session, code);
        write_msg(&mut w, &Msg::Hello { protocol: PROTOCOL, name: name.to_string(), color, proof, resume }).map_err(|e| Failed(e.to_string()))?;
        let welcome = match read_msg(&mut reader) {
            Ok(Msg::Welcome { peer, session, seq, snapshot, missed, ids, peers }) => Welcome { peer, session, seq, snapshot: snapshot.map(|p| *p), missed, ids, peers },
            Ok(Msg::Denied { reason }) => return Err(Denied(reason)),
            Ok(_) => return Err(Denied("The host answered something unexpected.".into())),
            Err(e) => return Err(Failed(format!("{addr}: {e}"))),
        };
        reader.set_read_timeout(None).map_err(|e| Failed(e.to_string()))?;

        let (etx, rx) = channel();
        std::thread::spawn(move || loop {
            let e = match read_msg(&mut reader) {
                Ok(m) => match event(m) {
                    Some(e) => e,
                    None => continue,
                },
                Err(e) => Event::Lost(format!("Connection to the host lost: {e}")),
            };
            let last = matches!(e, Event::Lost(_) | Event::Ended);
            if etx.send(e).is_err() || last {
                ctx.request_repaint();
                break;
            }
            ctx.request_repaint();
        });
        let (tx, wrx) = channel();
        let wstream = stream.try_clone().map_err(|e| Failed(e.to_string()))?;
        std::thread::spawn(move || writer(wstream, wrx));
        Ok((Client { peer: welcome.peer, session: welcome.session.clone(), tx, rx, stream }, welcome))
    }

    pub fn submit(&self, local: u64, ops: Vec<Op>) {
        let _ = self.tx.send(Msg::Submit { local, ops });
    }

    pub fn presence(&self, p: Presence) {
        let _ = self.tx.send(Msg::Presence(p));
    }

    pub fn request_ids(&self) {
        let _ = self.tx.send(Msg::IdRequest);
    }

    pub fn try_recv(&self) -> Option<Event> {
        self.rx.try_recv().ok()
    }

    /// For joining again after the connection dropped.
    pub fn resume(&self, seq: u64) -> Resume {
        Resume { session: self.session.clone(), peer: self.peer, seq }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // The writer sends Bye, then closes the connection once its queue is closed.
        let _ = self.tx.send(Msg::Bye);
    }
}

/// Close the connection at once, without saying goodbye (tests of dropped connections).
#[cfg(test)]
pub fn cut(c: Client) {
    let _ = c.stream.shutdown(std::net::Shutdown::Both);
    std::mem::forget(c);
}
