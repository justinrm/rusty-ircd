//! Incremental byte framing for IRC lines.
//!
//! The inbound budget is 512 bytes, counted as the payload plus a two-byte
//! CRLF. A lone LF is accepted in place of CRLF and consumes that same
//! two-byte budget, so both terminators allow at most 510 payload bytes.
//! A 511-byte payload is oversized for either terminator.
//!
//! An oversized line is reported once and is not returned in truncated form.
//! The framer then discards bytes until the next LF and resumes. A CR that
//! is not followed by LF is payload, not a delimiter. Parsing and connection
//! closure are separate from framing.

/// One completed framing outcome. Empty lines produce no event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameEvent {
    /// Payload with the delimiter removed.
    Message(Vec<u8>),
    /// The line exceeded the inbound budget and was discarded through its delimiter.
    Oversized,
}

/// Byte-oriented framer. It does not parse commands or close connections.
#[derive(Debug)]
pub struct Framer {
    buf: Vec<u8>,
    pending_cr: bool,
    discarding: bool,
}

const MAX_PAYLOAD: usize = 510;

impl Framer {
    /// Empty framer. At most 510 payload bytes and one pending CR are held.
    pub fn new() -> Self {
        Self {
            buf: Vec::with_capacity(MAX_PAYLOAD),
            pending_cr: false,
            discarding: false,
        }
    }

    /// Frame the next chunk. Input may be split at any byte.
    #[must_use]
    pub fn push(&mut self, input: &[u8]) -> Vec<FrameEvent> {
        let mut events = Vec::new();
        for &byte in input {
            self.feed(byte, &mut events);
        }
        events
    }

    /// `true` after an oversized line until its LF arrives.
    ///
    /// A connection can treat that interval as not currently frameable.
    /// Once the LF arrives, later lines are framed again.
    pub fn is_discarding(&self) -> bool {
        self.discarding
    }

    /// Payload bytes held, plus a pending CR that is not yet known to be a delimiter.
    pub fn buffered_len(&self) -> usize {
        self.buf.len() + usize::from(self.pending_cr)
    }

    fn feed(&mut self, byte: u8, events: &mut Vec<FrameEvent>) {
        if self.discarding {
            if byte == b'\n' {
                self.discarding = false;
            }
            return;
        }

        if self.pending_cr {
            self.pending_cr = false;
            if byte == b'\n' {
                self.finish(events);
                return;
            }
            if !self.push_payload(b'\r', events) {
                return;
            }
        }

        match byte {
            b'\r' => self.pending_cr = true,
            b'\n' => self.finish(events),
            _ => {
                let _ = self.push_payload(byte, events);
            }
        }
    }

    /// Store `byte`, or report the line oversized and start discarding it.
    fn push_payload(&mut self, byte: u8, events: &mut Vec<FrameEvent>) -> bool {
        if self.buf.len() == MAX_PAYLOAD {
            self.buf.clear();
            self.pending_cr = false;
            self.discarding = true;
            events.push(FrameEvent::Oversized);
            return false;
        }
        self.buf.push(byte);
        true
    }

    fn finish(&mut self, events: &mut Vec<FrameEvent>) {
        if self.buf.is_empty() {
            return;
        }
        let message = std::mem::replace(&mut self.buf, Vec::with_capacity(MAX_PAYLOAD));
        events.push(FrameEvent::Message(message));
    }
}

impl Default for Framer {
    fn default() -> Self {
        Self::new()
    }
}
