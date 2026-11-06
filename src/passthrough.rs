//! tmux passthrough (`allow-passthrough`): `ESC P tmux; <data> ESC \`, where
//! every ESC inside <data> is doubled, asks the multiplexer to hand <data> to
//! the outer terminal untouched. OpenTUI wraps its Kitty graphics and sixel
//! this way whenever `TMUX` is set, so without this the images never leave the
//! pane.
//!
//! The pane's parser thread unwraps envelopes before vt100 sees them (vte ends
//! the DCS at the first inner ESC), records the pane cursor at that point, and
//! queues the payload here. The server ships the queue as a frame one shot and
//! the client writes each payload at the matching screen cell.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

const INTRO: &[u8] = b"\x1bPtmux;";
/// An unterminated envelope larger than this is given up on.
const CARRY_MAX: usize = 4 << 20;
/// Payload bytes kept for a server with no client to take them.
const QUEUE_MAX: usize = 16 << 20;

static ALLOWED: AtomicBool = AtomicBool::new(false);
static QUEUE: Mutex<(Vec<String>, usize)> = Mutex::new((Vec::new(), 0));

pub(crate) fn set_allowed(value: &str) {
    ALLOWED.store(matches!(value, "on" | "all"), Ordering::Relaxed);
}

pub(crate) enum Piece {
    Text(Vec<u8>),
    Payload(Vec<u8>),
}

/// Holds the start of an envelope split across reads.
#[derive(Default)]
pub(crate) struct Unwrapper {
    carry: Vec<u8>,
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Length of the longest suffix of `buf` that is a proper prefix of INTRO.
fn partial_intro_len(buf: &[u8]) -> usize {
    (1..INTRO.len().min(buf.len() + 1))
        .rev()
        .find(|&n| buf.ends_with(&INTRO[..n]))
        .unwrap_or(0)
}

/// Unescape the envelope body starting at `start`; returns the payload and the
/// index just past the closing `ESC \`, or None when it is not complete yet.
fn unwrap_at(buf: &[u8], start: usize) -> Option<(Vec<u8>, usize)> {
    let mut out = Vec::new();
    let mut j = start;
    while j < buf.len() {
        if buf[j] == 0x1b {
            match *buf.get(j + 1)? {
                0x1b => {
                    out.push(0x1b);
                    j += 2;
                }
                b'\\' => return Some((out, j + 2)),
                _ => {
                    out.push(0x1b);
                    j += 1;
                }
            }
        } else {
            out.push(buf[j]);
            j += 1;
        }
    }
    None
}

impl Unwrapper {
    /// None: feed `bytes` to the parser as they are. Some: feed the pieces in
    /// order instead; anything unfinished is kept for the next batch.
    pub(crate) fn feed(&mut self, bytes: &[u8]) -> Option<Vec<Piece>> {
        if !ALLOWED.load(Ordering::Relaxed) && self.carry.is_empty() {
            return None;
        }
        if self.carry.is_empty() && find(bytes, INTRO).is_none() && partial_intro_len(bytes) == 0 {
            return None;
        }
        let mut buf = std::mem::take(&mut self.carry);
        buf.extend_from_slice(bytes);
        let mut pieces = Vec::new();
        let mut i = 0;
        while let Some(off) = find(&buf[i..], INTRO) {
            let at = i + off;
            if at > i {
                pieces.push(Piece::Text(buf[i..at].to_vec()));
            }
            match unwrap_at(&buf, at + INTRO.len()) {
                Some((payload, next)) => {
                    pieces.push(Piece::Payload(payload));
                    i = next;
                }
                None => {
                    if buf.len() - at <= CARRY_MAX {
                        self.carry = buf[at..].to_vec();
                    }
                    return Some(pieces);
                }
            }
        }
        let keep = partial_intro_len(&buf[i..]);
        let end = buf.len() - keep;
        if end > i {
            pieces.push(Piece::Text(buf[i..end].to_vec()));
        }
        self.carry = buf[end..].to_vec();
        Some(pieces)
    }
}

/// Queue one payload with the pane cursor (row, col) it was written at.
pub(crate) fn push(pane_id: usize, row: u16, col: u16, payload: &[u8]) {
    use base64::Engine;
    let item = format!(
        "{}:{}:{}:{}",
        pane_id,
        row,
        col,
        base64::engine::general_purpose::STANDARD.encode(payload)
    );
    crate::debug_log::server_log("passthrough", &format!("push pane={} row={} col={} len={}", pane_id, row, col, payload.len()));
    let Ok(mut q) = QUEUE.lock() else { return };
    q.1 += item.len();
    q.0.push(item);
    while q.1 > QUEUE_MAX && !q.0.is_empty() {
        let old = q.0.remove(0);
        q.1 -= old.len();
    }
}

/// Everything queued, as the frame's `passthrough` field holds it.
pub(crate) fn take_all() -> String {
    let Ok(mut q) = QUEUE.lock() else {
        return String::new();
    };
    q.1 = 0;
    std::mem::take(&mut q.0).join(",")
}

/// Decode the frame field into (pane, row, col, payload).
pub(crate) fn parse(field: &str) -> Vec<(usize, u16, u16, Vec<u8>)> {
    use base64::Engine;
    field
        .split(',')
        .filter_map(|item| {
            let mut it = item.splitn(4, ':');
            let pane = it.next()?.parse().ok()?;
            let row = it.next()?.parse().ok()?;
            let col = it.next()?.parse().ok()?;
            let data = base64::engine::general_purpose::STANDARD
                .decode(it.next()?)
                .ok()?;
            Some((pane, row, col, data))
        })
        .collect()
}
