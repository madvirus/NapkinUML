//! What session windows say to each other over TCP: JSON messages, each sent as a 4-byte
//! big-endian length and the JSON text.
//!
//! Joining: the host sends `Challenge`; the guest answers `Hello` with a proof that it knows the
//! invitation code (the code itself never crosses the network); the host answers `Welcome` (or
//! `Denied`). After that guests `Submit` ops and the host sends every `Batch` to everyone in
//! one order.
//!
//! Messages are not encrypted: sessions are meant for a trusted network (LAN or VPN).

use super::ops::Op;
use crate::model::Project;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Read, Write};
use std::ops::Range;

/// Changes when windows of different versions can no longer share a session.
pub const PROTOCOL: u32 = 1;
/// Largest message read (a whole project with its pictures).
pub const FRAME_LIMIT: usize = 128 * 1024 * 1024;
/// The session host's own peer number.
pub const HOST_PEER: u32 = 0;
/// Author of the host's clean-up batches (lines left without an end).
pub const SYSTEM_PEER: u32 = u32::MAX;

/// Someone in the session.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PeerInfo {
    pub peer: u32,
    pub name: String,
    pub color: [u8; 3],
}

/// Ops the host put in the session's order: number `seq`, sent by `author` as its `local`th
/// submission.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Batch {
    pub seq: u64,
    pub author: u32,
    pub local: u64,
    pub ops: Vec<Op>,
}

/// Where someone is and what they have selected.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Presence {
    #[serde(default)]
    pub peer: u32,
    pub diagram: Option<u64>,
    pub cursor: Option<(f32, f32)>,
    #[serde(default)]
    pub selection: Vec<u64>,
}

/// A guest coming back after its connection dropped.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Resume {
    pub session: String,
    pub peer: u32,
    /// The last batch it has.
    pub seq: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Msg {
    Challenge { nonce: String, session: String },
    Hello { protocol: u32, name: String, color: [u8; 3], proof: String, resume: Option<Resume> },
    /// `snapshot` is the whole project, or None for a guest resuming that gets the batches it
    /// missed in `missed` instead.
    Welcome { peer: u32, session: String, seq: u64, snapshot: Option<Box<Project>>, missed: Vec<Batch>, ids: Vec<Range<u64>>, peers: Vec<PeerInfo> },
    Denied { reason: String },
    Submit { local: u64, ops: Vec<Op> },
    Batch(Batch),
    Presence(Presence),
    IdRequest,
    IdGrant { ids: Range<u64> },
    PeerJoined(PeerInfo),
    PeerLeft { peer: u32 },
    Bye,
}

pub fn write_msg(w: &mut impl Write, m: &Msg) -> io::Result<()> {
    let body = serde_json::to_vec(m).map_err(io::Error::other)?;
    if body.len() > FRAME_LIMIT {
        return Err(io::Error::other("message too large"));
    }
    w.write_all(&(body.len() as u32).to_be_bytes())?;
    w.write_all(&body)?;
    w.flush()
}

pub fn read_msg(r: &mut impl Read) -> io::Result<Msg> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let len = u32::from_be_bytes(len) as usize;
    if len > FRAME_LIMIT {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "message too large"));
    }
    let mut body = vec![0u8; len];
    r.read_exact(&mut body)?;
    serde_json::from_slice(&body).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// 64 random bits (std's per-process random hash keys, fed a counter and the clock).
fn random_u64() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    h.finish()
}

pub fn random_hex(words: usize) -> String {
    (0..words).map(|_| format!("{:016x}", random_u64())).collect()
}

/// A new invitation code: 10 characters people can read out (no 0/O, 1/I), about 50 bits.
pub fn new_code() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut bits = random_u64();
    (0..10)
        .map(|_| {
            let c = ALPHABET[(bits & 31) as usize] as char;
            bits >>= 5;
            c
        })
        .collect()
}

/// The code as people may type it: no spaces or dashes, any case.
pub fn normalize_code(code: &str) -> String {
    code.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect()
}

/// What a guest answers a challenge with: proves it knows `code` without sending it.
pub fn proof(nonce: &str, session: &str, code: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"napkinuml-session-v1\n");
    h.update(nonce.as_bytes());
    h.update(b"\n");
    h.update(session.as_bytes());
    h.update(b"\n");
    h.update(normalize_code(code).as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Compare two proofs in time that does not depend on where they differ.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_roundtrip() {
        let msgs = vec![
            Msg::Challenge { nonce: "n".into(), session: "s".into() },
            Msg::Submit { local: 3, ops: vec![Op::DelShape { diagram: 1, id: 2 }] },
            Msg::Presence(Presence { peer: 1, diagram: Some(4), cursor: Some((1.0, 2.0)), selection: vec![5] }),
            Msg::IdGrant { ids: 10..20 },
            Msg::Welcome { peer: 1, session: "s".into(), seq: 0, snapshot: Some(Box::new(Project::sample())), missed: vec![], ids: vec![1..2], peers: vec![] },
            Msg::Bye,
        ];
        let mut buf = Vec::new();
        for m in &msgs {
            write_msg(&mut buf, m).unwrap();
        }
        let mut r = &buf[..];
        for m in &msgs {
            assert_eq!(&read_msg(&mut r).unwrap(), m);
        }
        assert!(read_msg(&mut r).is_err());
    }

    #[test]
    fn oversized_frame_refused() {
        let mut buf = ((FRAME_LIMIT + 1) as u32).to_be_bytes().to_vec();
        buf.extend_from_slice(b"{}");
        assert_eq!(read_msg(&mut &buf[..]).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn proofs() {
        let p = proof("nonce", "sess", "abcd-efgh 23");
        assert_eq!(p, proof("nonce", "sess", "ABCDEFGH23"));
        assert_ne!(p, proof("nonce2", "sess", "ABCDEFGH23"));
        assert_ne!(p, proof("nonce", "sess", "ABCDEFGH24"));
        assert!(same(&p, &p.clone()) && !same(&p, &proof("x", "sess", "y")));
        let (a, b) = (new_code(), new_code());
        assert_eq!(a.len(), 10);
        assert_ne!(a, b);
        assert_ne!(random_hex(2), random_hex(2));
    }
}
