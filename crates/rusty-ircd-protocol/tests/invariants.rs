use rusty_ircd_protocol::{FrameEvent, Framer, Message, encode};

#[test]
fn parse_and_encode_round_trip_semantically() {
    let payloads = [
        "PING",
        "PrivMsg #chan hello",
        "PRIVMSG #chan :hello there",
        "PRIVMSG #chan :",
        "PRIVMSG #chan ::-)",
        ":Fancy!User@Host.Example NICK victim",
        ":irc.example.com 001 ada :welcome",
        "FOOBAR",
        "001 ada :welcome",
    ];
    for payload in payloads {
        let message = Message::parse(payload.as_bytes()).unwrap();
        let encoded = message.encode().unwrap();
        assert!(encoded.ends_with(b"\r\n"), "{payload}");
        assert!(encoded.len() <= 512, "{payload}");
        let again = Message::parse(&encoded[..encoded.len() - 2]).unwrap();
        assert_eq!(message, again, "{payload}");
        assert_eq!(
            Message::parse(&encoded),
            Err(rusty_ircd_protocol::ParseError::EmbeddedCr)
        );
    }
}

#[test]
fn successful_encodings_are_valid_wire_lines() {
    let samples = [
        encode(None, "ping", &[]).unwrap(),
        encode(
            Some("irc.example.com"),
            "417",
            &["ada", "Input line was too long"],
        )
        .unwrap(),
        encode(None, "FOO", &["bar", ""]).unwrap(),
    ];
    for encoded in samples {
        assert!(encoded.len() <= 512);
        assert!(encoded.ends_with(b"\r\n"));
        assert!(!encoded[..encoded.len() - 2].contains(&b'\n'));
        assert!(!encoded[..encoded.len() - 2].contains(&b'\r'));
        assert!(!encoded.contains(&0));
        assert!(std::str::from_utf8(&encoded).is_ok());
        let message = Message::parse(&encoded[..encoded.len() - 2]).unwrap();
        assert_eq!(message.encode().unwrap(), encoded);
    }
}

#[test]
fn malformed_inputs_do_not_panic() {
    let samples: &[&[u8]] = &[
        b"",
        b"\0",
        b"\r",
        b"\n",
        b"@",
        b"@secret=hunter2 PING",
        b"\xff\xfe",
        b":",
        b":nick",
        b"PING \xff",
        b"1234",
        &[b'A'; 2000],
    ];
    for sample in samples {
        let _ = Message::parse(sample);
        let _ = encode(None, std::str::from_utf8(sample).unwrap_or("bad"), &[]);
    }
    let mut framer = Framer::new();
    for sample in samples {
        let _ = framer.push(sample);
        assert!(framer.buffered_len() <= 511);
    }
    let _ = framer.push(b"\n");
    assert_eq!(
        framer.push(b"PING\r\n"),
        vec![FrameEvent::Message(b"PING".to_vec())]
    );
    assert!(Message::parse(b"PING").is_ok());
}

#[test]
fn framer_output_parses_when_it_is_a_message() {
    let mut wire = b":Fancy!User@host PRIVMSG #chan :hi\r\n".to_vec();
    wire.extend_from_slice(b"\n");
    wire.extend(std::iter::repeat_n(b'Z', 511));
    wire.extend_from_slice(b"\nFOOBAR\n");
    let mut framer = Framer::new();
    let mut events = Vec::new();
    for chunk in wire.chunks(3) {
        events.extend(framer.push(chunk));
        assert!(framer.buffered_len() <= 511);
    }
    assert_eq!(
        events,
        vec![
            FrameEvent::Message(b":Fancy!User@host PRIVMSG #chan :hi".to_vec()),
            FrameEvent::Oversized,
            FrameEvent::Message(b"FOOBAR".to_vec()),
        ]
    );
    let parsed = Message::parse(b":Fancy!User@host PRIVMSG #chan :hi").unwrap();
    assert_eq!(parsed.source().unwrap().as_str(), "Fancy!User@host");
    assert_eq!(parsed.parameters()[1], "hi");
}
