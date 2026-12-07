//! IRC messages, parsing, and fallible serialization.
//!
//! A parsed message keeps a syntactically valid source and does not decide
//! whether that source is authoritative. Alphabetic commands are normalized
//! to uppercase. A trailing `:` is not stored separately from other parameters.
//!
//! [`Message::encode`] fails instead of truncating. Callers that need a
//! shorter trailing parameter fit it on a UTF-8 boundary before encoding.
//! Lines that start with `@` are rejected; message tags are not parsed.

use crate::error::{EncodeError, ParseError};

/// Maximum parameters this crate will serialize. Parsing accepts more.
const MAX_PARAMETERS: usize = 15;
/// Serialized line limit, including CRLF.
const MAX_MESSAGE_BYTES: usize = 512;

/// Three-digit IRC numeric. `417` is [`Numeric::ERR_INPUTTOOLONG`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numeric(u16);

impl Numeric {
    /// `417 ERR_INPUTTOOLONG`.
    pub const ERR_INPUTTOOLONG: Self = Self(417);

    /// `code` in `0..=999`.
    #[must_use]
    pub fn new(code: u16) -> Option<Self> {
        if code > 999 { None } else { Some(Self(code)) }
    }

    /// Numeric value. The wire form is three digits.
    #[must_use]
    pub fn code(self) -> u16 {
        self.0
    }
}

/// Normalized command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// One or more ASCII letters, stored in uppercase.
    Verb(String),
    /// Three-digit numeric.
    Numeric(Numeric),
}

/// Structurally valid source, preserved exactly as supplied.
///
/// The shape is `name`, `name@host`, `name!user`, or `name!user@host`.
/// Nickname policy is not applied here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    raw: String,
}

impl Source {
    /// Source text without the leading `:`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Nickname or server name.
    #[must_use]
    pub fn name(&self) -> &str {
        let end = self.raw.find(['!', '@']).unwrap_or(self.raw.len());
        &self.raw[..end]
    }

    /// Username when the source contains `!`.
    #[must_use]
    pub fn user(&self) -> Option<&str> {
        let after = self.raw.split_once('!')?.1;
        Some(after.split_once('@').map(|(user, _)| user).unwrap_or(after))
    }

    /// Host when the source contains `@`.
    #[must_use]
    pub fn host(&self) -> Option<&str> {
        self.raw.split_once('@').map(|(_, host)| host)
    }
}

/// Parsed IRC message.
///
/// Parameters are the semantic values. A trailing `:` is not retained as its
/// own field once it has been stripped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    source: Option<Source>,
    command: Command,
    parameters: Vec<String>,
}

impl Message {
    /// Parse one framed payload.
    ///
    /// The caller removes the line delimiter. This function does not apply
    /// the 512-byte framing budget and does not interpret `@` tags.
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        let text = std::str::from_utf8(bytes).map_err(|_| ParseError::InvalidUtf8)?;
        if text.as_bytes().contains(&0) {
            return Err(ParseError::EmbeddedNul);
        }
        if text.contains('\r') {
            return Err(ParseError::EmbeddedCr);
        }
        if text.contains('\n') {
            return Err(ParseError::EmbeddedLf);
        }
        if text.starts_with('@') {
            return Err(ParseError::UnsupportedTags);
        }
        parse_text(text)
    }

    /// Validate command, source, parameter count, placement, and controls.
    ///
    /// A message that is too long to encode is still returned. [`Self::encode`]
    /// rejects it without truncating.
    pub fn try_new(
        source: Option<&str>,
        command: &str,
        parameters: &[&str],
    ) -> Result<Self, EncodeError> {
        let command = checked_command(command)?;
        let source = checked_source(source)?;
        checked_parameters(parameters)?;
        Ok(Self {
            source,
            command,
            parameters: parameters
                .iter()
                .map(|parameter| (*parameter).to_string())
                .collect(),
        })
    }

    /// Serialize one CRLF-terminated line, or fail without truncating.
    pub fn encode(&self) -> Result<Vec<u8>, EncodeError> {
        let parameters: Vec<&str> = self.parameters.iter().map(String::as_str).collect();
        write_line(
            self.source.as_ref().map(Source::as_str),
            &self.command,
            &parameters,
        )
    }

    /// Preserved source. Parsing does not treat it as the command origin.
    #[must_use]
    pub fn source(&self) -> Option<&Source> {
        self.source.as_ref()
    }

    /// Normalized command.
    #[must_use]
    pub fn command(&self) -> &Command {
        &self.command
    }

    /// Parameters in order. An empty trailing parameter is `""`.
    #[must_use]
    pub fn parameters(&self) -> &[String] {
        &self.parameters
    }
}

/// Validate and serialize one message. The result is never a truncated line.
pub fn encode(
    source: Option<&str>,
    command: &str,
    parameters: &[&str],
) -> Result<Vec<u8>, EncodeError> {
    Message::try_new(source, command, parameters)?.encode()
}

fn parse_text(text: &str) -> Result<Message, ParseError> {
    let mut rest = text;
    let source = if let Some(stripped) = rest.strip_prefix(':') {
        let (raw, after) = stripped.split_once(' ').ok_or(ParseError::InvalidMessage)?;
        if !valid_source(raw) {
            return Err(ParseError::InvalidSource);
        }
        rest = after;
        Some(Source {
            raw: raw.to_string(),
        })
    } else {
        None
    };

    rest = rest.trim_start_matches(' ');
    if rest.is_empty() {
        return Err(ParseError::InvalidMessage);
    }
    let (command_text, after_command) = match rest.split_once(' ') {
        Some((command, after)) => (command, after),
        None => (rest, ""),
    };
    if command_text.is_empty() {
        return Err(ParseError::InvalidMessage);
    }
    let command = command_value(command_text).ok_or(ParseError::InvalidCommand)?;
    Ok(Message {
        source,
        command,
        parameters: parse_parameters(after_command),
    })
}

fn parse_parameters(mut rest: &str) -> Vec<String> {
    let mut parameters = Vec::new();
    loop {
        rest = rest.trim_start_matches(' ');
        if rest.is_empty() {
            break;
        }
        if let Some(trailing) = rest.strip_prefix(':') {
            parameters.push(trailing.to_string());
            break;
        }
        let (middle, next) = match rest.split_once(' ') {
            Some((middle, next)) => (middle, next),
            None => (rest, ""),
        };
        parameters.push(middle.to_string());
        rest = next;
    }
    parameters
}

fn checked_command(command: &str) -> Result<Command, EncodeError> {
    reject_controls(command)?;
    command_value(command).ok_or(EncodeError::InvalidCommand)
}

fn checked_source(source: Option<&str>) -> Result<Option<Source>, EncodeError> {
    let Some(raw) = source else {
        return Ok(None);
    };
    reject_controls(raw)?;
    if !valid_source(raw) {
        return Err(EncodeError::InvalidSource);
    }
    Ok(Some(Source {
        raw: raw.to_string(),
    }))
}

fn checked_parameters(parameters: &[&str]) -> Result<(), EncodeError> {
    for parameter in parameters {
        reject_controls(parameter)?;
    }
    if parameters.len() > MAX_PARAMETERS {
        return Err(EncodeError::TooManyParameters);
    }
    if let Some((_, middles)) = parameters.split_last() {
        for middle in middles {
            if needs_colon(middle) {
                return Err(EncodeError::IllegalMiddleParameter);
            }
        }
    }
    Ok(())
}

fn reject_controls(text: &str) -> Result<(), EncodeError> {
    if text.as_bytes().contains(&0) {
        Err(EncodeError::EmbeddedNul)
    } else if text.contains('\r') {
        Err(EncodeError::EmbeddedCr)
    } else if text.contains('\n') {
        Err(EncodeError::EmbeddedLf)
    } else {
        Ok(())
    }
}

fn command_value(text: &str) -> Option<Command> {
    if text.len() == 3 && text.bytes().all(|byte| byte.is_ascii_digit()) {
        let mut code = 0u16;
        for byte in text.bytes() {
            code = code * 10 + u16::from(byte - b'0');
        }
        return Some(Command::Numeric(Numeric(code)));
    }
    if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return Some(Command::Verb(text.to_ascii_uppercase()));
    }
    None
}

fn valid_source(raw: &str) -> bool {
    if raw.is_empty() || raw.contains(' ') {
        return false;
    }
    let (name, rest) = match raw.split_once('!') {
        Some((name, rest)) => {
            if name.is_empty() || rest.is_empty() || name.contains('@') {
                return false;
            }
            (name, Some(rest))
        }
        None => (raw, None),
    };
    match rest {
        Some(rest) => match rest.split_once('@') {
            Some((user, host)) => {
                !user.is_empty() && !host.is_empty() && !user.contains('!') && !host.contains('@')
            }
            None => !rest.contains('!'),
        },
        None => match name.split_once('@') {
            Some((name, host)) => !name.is_empty() && !host.is_empty() && !host.contains('@'),
            None => true,
        },
    }
}

fn needs_colon(parameter: &str) -> bool {
    parameter.is_empty() || parameter.contains(' ') || parameter.starts_with(':')
}

fn command_len(command: &Command) -> usize {
    match command {
        Command::Verb(verb) => verb.len(),
        Command::Numeric(_) => 3,
    }
}

fn write_line(
    source: Option<&str>,
    command: &Command,
    parameters: &[&str],
) -> Result<Vec<u8>, EncodeError> {
    if let Some(raw) = source {
        reject_controls(raw)?;
        if !valid_source(raw) {
            return Err(EncodeError::InvalidSource);
        }
    }
    checked_parameters(parameters)?;
    let Some(len) = encoded_len(source, command, parameters) else {
        return Err(EncodeError::MessageTooLong);
    };
    if len > MAX_MESSAGE_BYTES {
        return Err(EncodeError::MessageTooLong);
    }

    let mut out = Vec::with_capacity(len);
    if let Some(raw) = source {
        out.push(b':');
        out.extend(raw.as_bytes());
        out.push(b' ');
    }
    match command {
        Command::Verb(verb) => out.extend(verb.as_bytes()),
        Command::Numeric(numeric) => write_numeric(*numeric, &mut out),
    }
    if let Some((last, middles)) = parameters.split_last() {
        for middle in middles {
            out.push(b' ');
            out.extend(middle.as_bytes());
        }
        out.push(b' ');
        if needs_colon(last) {
            out.push(b':');
        }
        out.extend(last.as_bytes());
    }
    out.extend(b"\r\n");
    Ok(out)
}

fn write_numeric(numeric: Numeric, out: &mut Vec<u8>) {
    let code = numeric.code();
    let hundreds = u8::try_from(code / 100).unwrap_or(0);
    let tens = u8::try_from((code / 10) % 10).unwrap_or(0);
    let ones = u8::try_from(code % 10).unwrap_or(0);
    out.push(b'0' + hundreds);
    out.push(b'0' + tens);
    out.push(b'0' + ones);
}

fn encoded_len(source: Option<&str>, command: &Command, parameters: &[&str]) -> Option<usize> {
    let mut len = 2usize.checked_add(command_len(command))?;
    if let Some(raw) = source {
        len = len.checked_add(raw.len())?.checked_add(2)?;
    }
    if let Some((last, middles)) = parameters.split_last() {
        for middle in middles {
            len = len.checked_add(middle.len())?.checked_add(1)?;
        }
        len = len
            .checked_add(1)?
            .checked_add(usize::from(needs_colon(last)))?
            .checked_add(last.len())?;
    }
    Some(len)
}
