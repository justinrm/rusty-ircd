//! IRC framing, messages, and ASCII casemapping.
//!
//! Input is framed as bytes, then parsed as UTF-8. The crate does not open
//! sockets, store clients or channels, or read configuration. It does not
//! depend on Tokio.
//!
//! # Framing
//!
//! [`Framer`] accepts CRLF and a lone LF. Both count against a 512-byte
//! budget that includes a two-byte delimiter, so the payload limit is 510
//! bytes. An oversized line becomes [`FrameEvent::Oversized`] and is not
//! truncated. Bytes until the next LF are discarded, and framing then
//! resumes. A lone CR is not a delimiter.
//!
//! # Messages
//!
//! [`Message::parse`] keeps a syntactically valid client source and rejects
//! `@` tagged lines without reading them as tags. [`Message::encode`] writes
//! one CRLF-terminated line or returns an error. It does not truncate.
//! [`Numeric::ERR_INPUTTOOLONG`] is numeric `417`. Encoding it does not send
//! it, and it does not detect an oversized frame.
//!
//! # Casemapping
//!
//! [`equivalent`] with [`CaseMapping::Ascii`] folds `A-Z` only. Display
//! strings are left unchanged.

mod case;
mod error;
mod frame;
mod message;

pub use case::{CaseMapping, canonical, equivalent};
pub use error::{EncodeError, ParseError};
pub use frame::{FrameEvent, Framer};
pub use message::{Command, Message, Numeric, Source, encode};
