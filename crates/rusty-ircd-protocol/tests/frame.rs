use rusty_ircd_protocol::{FrameEvent, Framer};

fn frame(chunks: &[&[u8]]) -> (Vec<FrameEvent>, Framer) {
    let mut framer = Framer::new();
    let mut events = Vec::new();
    for chunk in chunks {
        events.extend(framer.push(chunk));
    }
    (events, framer)
}

#[test]
fn complete_crlf_message_strips_delimiter() {
    let (events, framer) = frame(&[b"PING\r\n"]);
    assert_eq!(events, vec![FrameEvent::Message(b"PING".to_vec())]);
    assert!(!framer.is_discarding());
    assert_eq!(framer.buffered_len(), 0);
}

#[test]
fn complete_lone_lf_message_strips_delimiter() {
    let (events, _) = frame(&[b"PONG token\n"]);
    assert_eq!(events, vec![FrameEvent::Message(b"PONG token".to_vec())]);
}

#[test]
fn every_split_of_crlf_yields_one_message() {
    let wire = b"PRIVMSG #a :hi\r\n";
    for split in 0..=wire.len() {
        let (events, framer) = frame(&[&wire[..split], &wire[split..]]);
        assert_eq!(
            events,
            vec![FrameEvent::Message(b"PRIVMSG #a :hi".to_vec())],
            "split {split}"
        );
        assert_eq!(framer.buffered_len(), 0);
        assert!(!framer.is_discarding());
    }
}

#[test]
fn every_split_of_lone_lf_yields_one_message() {
    let wire = b"NICK ada\n";
    for split in 0..=wire.len() {
        let (events, _) = frame(&[&wire[..split], &wire[split..]]);
        assert_eq!(
            events,
            vec![FrameEvent::Message(b"NICK ada".to_vec())],
            "split {split}"
        );
    }
}

#[test]
fn cr_and_lf_arriving_separately_are_one_delimiter() {
    let (events, framer) = frame(&[b"PING\r", b"\n"]);
    assert_eq!(events, vec![FrameEvent::Message(b"PING".to_vec())]);
    assert_eq!(framer.buffered_len(), 0);
}

#[test]
fn several_messages_in_one_chunk() {
    let (events, _) = frame(&[b"A\r\nB\nC\r\n"]);
    assert_eq!(
        events,
        vec![
            FrameEvent::Message(b"A".to_vec()),
            FrameEvent::Message(b"B".to_vec()),
            FrameEvent::Message(b"C".to_vec()),
        ]
    );
}

#[test]
fn empty_lines_are_ignored() {
    let (events, framer) = frame(&[b"\r\n\n\r\nPING\r\n\n"]);
    assert_eq!(events, vec![FrameEvent::Message(b"PING".to_vec())]);
    assert_eq!(framer.buffered_len(), 0);
}

#[test]
fn lone_cr_is_payload_not_a_delimiter() {
    let (events, _) = frame(&[b"A\rB\n"]);
    assert_eq!(events, vec![FrameEvent::Message(b"A\rB".to_vec())]);
}

#[test]
fn payload_of_510_with_crlf_is_accepted() {
    let mut wire = vec![b'A'; 510];
    wire.extend_from_slice(b"\r\n");
    let (events, framer) = frame(&[&wire]);
    assert_eq!(events, vec![FrameEvent::Message(vec![b'A'; 510])]);
    assert!(!framer.is_discarding());
}

#[test]
fn payload_of_510_with_lone_lf_is_accepted() {
    let mut wire = vec![b'B'; 510];
    wire.push(b'\n');
    let (events, _) = frame(&[&wire]);
    assert_eq!(events, vec![FrameEvent::Message(vec![b'B'; 510])]);
}

#[test]
fn payload_of_511_with_lone_lf_is_oversized_and_not_truncated() {
    let mut wire = vec![b'C'; 511];
    wire.push(b'\n');
    let (events, framer) = frame(&[&wire]);
    assert_eq!(events, vec![FrameEvent::Oversized]);
    assert!(!framer.is_discarding());
    assert_eq!(framer.buffered_len(), 0);
}

#[test]
fn payload_of_511_with_crlf_is_oversized() {
    let mut wire = vec![b'D'; 511];
    wire.extend_from_slice(b"\r\n");
    let (events, _) = frame(&[&wire]);
    assert_eq!(events, vec![FrameEvent::Oversized]);
}

#[test]
fn pending_cr_at_510_completes_a_crlf_message() {
    let mut framer = Framer::new();
    assert!(framer.push(&vec![b'Q'; 510]).is_empty());
    assert_eq!(framer.buffered_len(), 510);
    assert!(framer.push(b"\r").is_empty());
    assert_eq!(framer.buffered_len(), 511);
    assert_eq!(
        framer.push(b"\n"),
        vec![FrameEvent::Message(vec![b'Q'; 510])]
    );
}

#[test]
fn pending_cr_at_510_followed_by_data_is_oversized() {
    let mut framer = Framer::new();
    let _ = framer.push(&vec![b'Q'; 510]);
    let _ = framer.push(b"\r");
    assert_eq!(framer.push(b"X"), vec![FrameEvent::Oversized]);
    assert!(framer.is_discarding());
    assert_eq!(framer.buffered_len(), 0);
}

#[test]
fn oversized_line_resynchronizes_on_lf_and_frames_the_next_message() {
    let mut wire = vec![b'Z'; 600];
    wire.extend_from_slice(b"\nPING\r\n");
    let (events, framer) = frame(&[&wire]);
    assert_eq!(
        events,
        vec![FrameEvent::Oversized, FrameEvent::Message(b"PING".to_vec()),]
    );
    assert!(!framer.is_discarding());
}

#[test]
fn repeated_oversized_lines_stay_bounded_and_then_frame() {
    let mut framer = Framer::new();
    let mut chunk = vec![b'Z'; 800];
    chunk.extend_from_slice(b"\r\n");
    for _ in 0..50 {
        assert_eq!(framer.push(&chunk), vec![FrameEvent::Oversized]);
        assert!(framer.buffered_len() <= 511);
        assert!(!framer.is_discarding());
    }
    assert_eq!(
        framer.push(b"OK\n"),
        vec![FrameEvent::Message(b"OK".to_vec())]
    );
}

#[test]
fn byte_at_a_time_oversized_input_emits_once_and_never_buffers_past_511() {
    let mut framer = Framer::new();
    let mut oversized_at = None;
    for i in 0..2000 {
        let events = framer.push(b"B");
        assert!(framer.buffered_len() <= 511);
        if !events.is_empty() {
            assert_eq!(events, vec![FrameEvent::Oversized]);
            assert!(oversized_at.is_none());
            oversized_at = Some(i);
        }
    }
    assert_eq!(oversized_at, Some(510));
    assert!(framer.is_discarding());
    assert_eq!(framer.buffered_len(), 0);
    assert_eq!(
        framer.push(b"\nPING\n"),
        vec![FrameEvent::Message(b"PING".to_vec())]
    );
}

#[test]
fn fragmented_mix_matches_one_shot_and_stays_bounded() {
    let mut wire = b"ONE\r\n".to_vec();
    wire.extend(std::iter::repeat_n(b'X', 700));
    wire.extend_from_slice(b"\nTWO\n");
    let expected = vec![
        FrameEvent::Message(b"ONE".to_vec()),
        FrameEvent::Oversized,
        FrameEvent::Message(b"TWO".to_vec()),
    ];
    assert_eq!(Framer::new().push(&wire), expected);
    for size in [1usize, 2, 3, 5, 510, 511] {
        let mut framer = Framer::new();
        let mut events = Vec::new();
        for chunk in wire.chunks(size) {
            events.extend(framer.push(chunk));
            assert!(framer.buffered_len() <= 511);
        }
        assert_eq!(events, expected, "chunk {size}");
        assert!(!framer.is_discarding());
    }
}

#[test]
fn arbitrary_bytes_do_not_panic_and_a_later_message_frames() {
    let mut framer = Framer::new();
    let garbage: Vec<u8> = (0u8..=255).collect();
    let _ = framer.push(&garbage);
    assert!(framer.buffered_len() <= 511);
    let _ = framer.push(b"\n");
    assert_eq!(
        framer.push(b"PING\r\n"),
        vec![FrameEvent::Message(b"PING".to_vec())]
    );
}
