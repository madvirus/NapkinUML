//! Shared sessions: several windows, on one computer or across a network, edit one project at
//! the same time. One window hosts the session and puts everyone's changes in order.
//!
//! - `ops`: changes as small field-level operations (`diff`, `apply`).
//! - `proto`: the messages windows exchange over TCP.
//! - `replica`: a window's copy of the project, its own unconfirmed ops on top.
//! - `host` / `client`: the network side; the window reads `Event`s from them once per frame.
#![allow(dead_code)] // Parts the window does not use yet.

pub mod client;
pub mod host;
pub mod ops;
pub mod proto;
pub mod replica;
#[cfg(test)]
mod tests;

use ops::Op;
use proto::{write_msg, Batch, Msg, PeerInfo, Presence};
use std::net::{Shutdown, TcpStream};
use std::ops::Range;
use std::sync::mpsc::Receiver;

/// Port a session listens on unless the user picks another.
pub const DEFAULT_PORT: u16 = 7341;

/// Something that happened in the session, for the window to handle on its own thread.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Batch(Batch),
    Presence(Presence),
    PeerJoined(PeerInfo),
    PeerLeft(u32),
    /// More ids for `Project::id_blocks`.
    Ids(Range<u64>),
    /// The connection to the host broke (guests only); joining again may work.
    Lost(String),
    /// The host ended the session (guests only).
    Ended,
}

/// The event a message from the network means, if any.
fn event(m: Msg) -> Option<Event> {
    Some(match m {
        Msg::Batch(b) => Event::Batch(b),
        Msg::Presence(p) => Event::Presence(p),
        Msg::PeerJoined(p) => Event::PeerJoined(p),
        Msg::PeerLeft { peer } => Event::PeerLeft(peer),
        Msg::IdGrant { ids } => Event::Ids(ids),
        Msg::Bye => Event::Ended,
        _ => return None,
    })
}

/// Write queued messages to `stream` until the queue closes or writing fails, then close the
/// connection (which also ends the thread reading it).
fn writer(mut stream: TcpStream, rx: Receiver<Msg>) {
    while let Ok(m) = rx.recv() {
        if write_msg(&mut stream, &m).is_err() {
            break;
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}

/// The window's side of a session: hosting it or a guest in it.
pub enum Session {
    Host(host::Host),
    Guest(client::Client),
}

impl Session {
    pub fn me(&self) -> u32 {
        match self {
            Session::Host(_) => proto::HOST_PEER,
            Session::Guest(c) => c.peer,
        }
    }
    pub fn submit(&self, local: u64, ops: Vec<Op>) {
        match self {
            Session::Host(h) => h.submit(local, ops),
            Session::Guest(c) => c.submit(local, ops),
        }
    }
    pub fn presence(&self, p: Presence) {
        match self {
            Session::Host(h) => h.presence(p),
            Session::Guest(c) => c.presence(p),
        }
    }
    /// Ask for more ids; they arrive as `Event::Ids`.
    pub fn request_ids(&self) {
        match self {
            Session::Host(h) => h.request_ids(),
            Session::Guest(c) => c.request_ids(),
        }
    }
    pub fn try_recv(&self) -> Option<Event> {
        match self {
            Session::Host(h) => h.try_recv(),
            Session::Guest(c) => c.try_recv(),
        }
    }
}
