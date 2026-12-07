use rusty_ircd_protocol::{Command, EncodeError, Message, Numeric, encode};

#[test]
fn valid_message_is_crlf_terminated() {
    let encoded = encode(None, "ping", &["ada"]).unwrap();
    assert_eq!(encoded, b"PING ada\r\n");
}

#[test]
fn source_and_trailing_parameter() {
    let encoded = encode(
        Some("irc.example.com"),
        "PRIVMSG",
        &["#chan", "hello there"],
    )
    .unwrap();
    assert_eq!(encoded, b":irc.example.com PRIVMSG #chan :hello there\r\n");
}

#[test]
fn empty_trailing_and_leading_colon_data() {
    assert_eq!(encode(None, "FOO", &["bar", ""]).unwrap(), b"FOO bar :\r\n");
    assert_eq!(encode(None, "FOO", &[":-)"]).unwrap(), b"FOO ::-)\r\n");
}

#[test]
fn exact_512_byte_line_encodes_and_513_does_not() {
    let ok_param = "a".repeat(505);
    let encoded = encode(None, "PING", &[&ok_param]).unwrap();
    assert_eq!(encoded.len(), 512);
    assert!(encoded.ends_with(b"\r\n"));
    assert_eq!(&encoded[..5], b"PING ");

    let too_long = "a".repeat(506);
    assert_eq!(
        encode(None, "PING", &[&too_long]),
        Err(EncodeError::MessageTooLong)
    );
}

#[test]
fn grammatically_valid_overlong_message_is_not_truncated() {
    let trailing = "a".repeat(600);
    let message = Message::try_new(None, "PING", &[&trailing]).unwrap();
    assert_eq!(message.parameters(), &[trailing]);
    assert_eq!(message.encode(), Err(EncodeError::MessageTooLong));
}

#[test]
fn caller_fits_utf8_on_a_char_boundary_before_encode() {
    let mut trailing = "a".repeat(503);
    trailing.push('é');
    trailing.push('b');
    assert_eq!(
        encode(None, "PING", &[&trailing]),
        Err(EncodeError::MessageTooLong)
    );

    let budget = 512 - b"PING \r\n".len();
    let fitted = &trailing[..trailing.floor_char_boundary(budget)];
    assert!(fitted.ends_with('é'));
    assert!(!fitted.contains('b'));
    let encoded = encode(None, "PING", &[fitted]).unwrap();
    assert_eq!(encoded.len(), 512);
    assert!(std::str::from_utf8(&encoded).is_ok());
    assert!(encoded.ends_with("é\r\n".as_bytes()));
}

#[test]
fn invalid_commands_and_sources() {
    assert_eq!(encode(None, "", &[]), Err(EncodeError::InvalidCommand));
    assert_eq!(encode(None, "1", &[]), Err(EncodeError::InvalidCommand));
    assert_eq!(encode(None, "PI NG", &[]), Err(EncodeError::InvalidCommand));
    assert_eq!(
        encode(Some("nick!"), "PING", &[]),
        Err(EncodeError::InvalidSource)
    );
    assert_eq!(
        encode(Some("!user@host"), "PING", &[]),
        Err(EncodeError::InvalidSource)
    );
    assert_eq!(
        encode(Some("a b"), "PING", &[]),
        Err(EncodeError::InvalidSource)
    );
    assert_eq!(encode(None, "FOO\0", &[]), Err(EncodeError::EmbeddedNul));
}

#[test]
fn parameter_count_and_illegal_middle_placement() {
    let ok: Vec<String> = (0..15).map(|index| format!("p{index}")).collect();
    let ok_refs: Vec<&str> = ok.iter().map(String::as_str).collect();
    let encoded = encode(None, "CMD", &ok_refs).unwrap();
    let mut expected = b"CMD".to_vec();
    for param in &ok {
        expected.push(b' ');
        expected.extend(param.as_bytes());
    }
    expected.extend_from_slice(b"\r\n");
    assert_eq!(encoded, expected);

    let too_many: Vec<String> = (0..16).map(|index| format!("p{index}")).collect();
    let too_many_refs: Vec<&str> = too_many.iter().map(String::as_str).collect();
    assert_eq!(
        encode(None, "CMD", &too_many_refs),
        Err(EncodeError::TooManyParameters)
    );
    assert_eq!(
        encode(None, "FOO", &["", "x"]),
        Err(EncodeError::IllegalMiddleParameter)
    );
    assert_eq!(
        encode(None, "FOO", &["a b", "c"]),
        Err(EncodeError::IllegalMiddleParameter)
    );
    assert_eq!(
        encode(None, "FOO", &[":a", "b"]),
        Err(EncodeError::IllegalMiddleParameter)
    );
}

#[test]
fn embedded_controls_are_rejected() {
    assert_eq!(
        encode(None, "FOO", &["a\0b"]),
        Err(EncodeError::EmbeddedNul)
    );
    assert_eq!(encode(None, "FOO", &["a\rb"]), Err(EncodeError::EmbeddedCr));
    assert_eq!(encode(None, "FOO", &["a\nb"]), Err(EncodeError::EmbeddedLf));
    assert_eq!(
        encode(Some("a\0"), "FOO", &[]),
        Err(EncodeError::EmbeddedNul)
    );
    let rendered = format!(
        "{} {:?}",
        EncodeError::EmbeddedNul,
        EncodeError::EmbeddedNul
    );
    assert!(!rendered.contains("hunter2"));
}

#[test]
fn numeric_417_representation_and_encoding() {
    assert_eq!(Numeric::ERR_INPUTTOOLONG.code(), 417);
    assert_eq!(Numeric::new(417), Some(Numeric::ERR_INPUTTOOLONG));
    assert_eq!(Numeric::new(0).unwrap().code(), 0);
    assert_eq!(Numeric::new(999).unwrap().code(), 999);
    assert_eq!(Numeric::new(1000), None);

    let message = Message::try_new(
        Some("irc.example.com"),
        "417",
        &["ada", "Input line was too long"],
    )
    .unwrap();
    assert_eq!(
        message.command(),
        &Command::Numeric(Numeric::ERR_INPUTTOOLONG)
    );
    assert_eq!(
        message.encode().unwrap(),
        b":irc.example.com 417 ada :Input line was too long\r\n"
    );
}

#[test]
fn encode_errors_do_not_include_parameter_text() {
    let err = encode(None, "PASS", &["hunter2\0"]).unwrap_err();
    assert_eq!(err, EncodeError::EmbeddedNul);
    let rendered = format!("{err} {err:?}");
    assert!(!rendered.contains("hunter2"));
    assert!(!rendered.contains("PASS"));
}
