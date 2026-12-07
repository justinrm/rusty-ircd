//! Protocol errors. Display text never includes message contents.

use std::fmt;

/// A framed byte slice could not be parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The frame is not UTF-8.
    InvalidUtf8,
    /// The frame contains a NUL byte.
    EmbeddedNul,
    /// The frame contains a CR byte.
    EmbeddedCr,
    /// The frame contains an LF byte.
    EmbeddedLf,
    /// The line starts with `@`. Message tags are not supported.
    UnsupportedTags,
    /// The line is empty or is not a command with optional source and parameters.
    InvalidMessage,
    /// The command is not one or more ASCII letters or three ASCII digits.
    InvalidCommand,
    /// The source is not `name`, `name@host`, `name!user`, or `name!user@host`.
    InvalidSource,
}

impl ParseError {
    fn text(self) -> &'static str {
        match self {
            Self::InvalidUtf8 => "invalid UTF-8",
            Self::EmbeddedNul => "embedded NUL",
            Self::EmbeddedCr => "embedded CR",
            Self::EmbeddedLf => "embedded LF",
            Self::UnsupportedTags => "message tags are not supported",
            Self::InvalidMessage => "invalid IRC message",
            Self::InvalidCommand => "invalid IRC command",
            Self::InvalidSource => "invalid IRC source",
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl std::error::Error for ParseError {}

/// A structured message could not be serialized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    /// The command is not one or more ASCII letters or three ASCII digits.
    InvalidCommand,
    /// The source is not `name`, `name@host`, `name!user`, or `name!user@host`.
    InvalidSource,
    /// More than 15 parameters were supplied.
    TooManyParameters,
    /// A non-final parameter is empty, contains a space, or starts with `:`.
    IllegalMiddleParameter,
    /// A command, source, or parameter contains a NUL byte.
    EmbeddedNul,
    /// A command, source, or parameter contains a CR byte.
    EmbeddedCr,
    /// A command, source, or parameter contains an LF byte.
    EmbeddedLf,
    /// The CRLF-terminated line would exceed 512 bytes. Nothing was truncated.
    MessageTooLong,
}

impl EncodeError {
    fn text(self) -> &'static str {
        match self {
            Self::InvalidCommand => "invalid IRC command",
            Self::InvalidSource => "invalid IRC source",
            Self::TooManyParameters => "too many parameters",
            Self::IllegalMiddleParameter => "illegal middle parameter",
            Self::EmbeddedNul => "embedded NUL",
            Self::EmbeddedCr => "embedded CR",
            Self::EmbeddedLf => "embedded LF",
            Self::MessageTooLong => "message exceeds 512 bytes",
        }
    }
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl std::error::Error for EncodeError {}
