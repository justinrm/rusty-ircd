use rusty_ircd_protocol::{Command, Message, Numeric, ParseError};

fn parse(payload: &str) -> Result<Message, ParseError> {
    Message::parse(payload.as_bytes())
}

#[test]
fn command_without_parameters() {
    let message = parse("PING").unwrap();
    assert_eq!(message.command(), &Command::Verb("PING".to_string()));
    assert!(message.parameters().is_empty());
    assert!(message.source().is_none());
}

#[test]
fn middle_parameters_and_command_normalization() {
    let message = parse("PrivMsg #chan hello").unwrap();
    assert_eq!(message.command(), &Command::Verb("PRIVMSG".to_string()));
    assert_eq!(
        message.parameters(),
        &["#chan".to_string(), "hello".to_string()]
    );
}

#[test]
fn trailing_parameter_keeps_spaces_and_matches_unmarked_form() {
    let marked = parse("PRIVMSG #chan :hello there").unwrap();
    let unmarked = parse("PRIVMSG #chan hello").unwrap();
    assert_eq!(
        marked.parameters(),
        &["#chan".to_string(), "hello there".to_string()]
    );
    assert_eq!(parse("PRIVMSG #chan :hello").unwrap(), unmarked);
}

#[test]
fn empty_trailing_parameter() {
    let message = parse("PRIVMSG #chan :").unwrap();
    assert_eq!(message.parameters(), &["#chan".to_string(), String::new()]);
}

#[test]
fn trailing_parameter_may_start_with_colon() {
    let message = parse("PRIVMSG #chan ::-)").unwrap();
    assert_eq!(
        message.parameters(),
        &["#chan".to_string(), ":-)".to_string()]
    );
}

#[test]
fn colon_inside_a_middle_parameter_is_data() {
    let message = parse("FOO bar:baz qux").unwrap();
    assert_eq!(
        message.parameters(),
        &["bar:baz".to_string(), "qux".to_string()]
    );
}

#[test]
fn extra_spaces_do_not_create_empty_parameters() {
    assert_eq!(parse("FOO  bar   ").unwrap(), parse("FOO bar").unwrap());
}

#[test]
fn client_source_is_preserved_and_is_not_the_command() {
    let message = parse(":Fancy!User@Host.Example NICK victim").unwrap();
    let source = message.source().unwrap();
    assert_eq!(source.as_str(), "Fancy!User@Host.Example");
    assert_eq!(source.name(), "Fancy");
    assert_eq!(source.user(), Some("User"));
    assert_eq!(source.host(), Some("Host.Example"));
    assert_eq!(message.command(), &Command::Verb("NICK".to_string()));
    assert_eq!(message.parameters(), &["victim".to_string()]);
}

#[test]
fn source_forms() {
    let server = parse(":irc.example.com PING").unwrap();
    let source = server.source().unwrap();
    assert_eq!(source.name(), "irc.example.com");
    assert_eq!(source.user(), None);
    assert_eq!(source.host(), None);

    let nick_host = parse(":ada@host QUIT").unwrap();
    assert_eq!(nick_host.source().unwrap().name(), "ada");
    assert_eq!(nick_host.source().unwrap().host(), Some("host"));
    assert_eq!(nick_host.source().unwrap().user(), None);

    let nick_user = parse(":ada!user QUIT").unwrap();
    assert_eq!(nick_user.source().unwrap().user(), Some("user"));
    assert_eq!(nick_user.source().unwrap().host(), None);
}

#[test]
fn numeric_command_keeps_three_digits() {
    let message = parse("001 ada :welcome").unwrap();
    assert_eq!(
        message.command(),
        &Command::Numeric(Numeric::new(1).unwrap())
    );
    assert_eq!(
        message.parameters(),
        &["ada".to_string(), "welcome".to_string()]
    );
}

#[test]
fn unknown_command_is_syntactically_valid() {
    let message = parse("FOOBAR one").unwrap();
    assert_eq!(message.command(), &Command::Verb("FOOBAR".to_string()));
    assert_eq!(message.parameters(), &["one".to_string()]);
}

#[test]
fn sixteen_parameters_parse() {
    let mut payload = String::from("CMD");
    for index in 0..16 {
        payload.push(' ');
        payload.push_str(&format!("p{index}"));
    }
    let message = parse(&payload).unwrap();
    assert_eq!(message.parameters().len(), 16);
    assert_eq!(message.parameters()[15], "p15");
}

#[test]
fn embedded_controls_and_invalid_utf8() {
    assert_eq!(
        Message::parse(b"PING secret\0"),
        Err(ParseError::EmbeddedNul)
    );
    assert_eq!(Message::parse(b"PING a\rb"), Err(ParseError::EmbeddedCr));
    assert_eq!(Message::parse(b"PING a\nb"), Err(ParseError::EmbeddedLf));
    assert_eq!(Message::parse(b"PING \xff"), Err(ParseError::InvalidUtf8));
}

#[test]
fn malformed_syntax() {
    assert_eq!(Message::parse(b""), Err(ParseError::InvalidMessage));
    assert_eq!(parse(":only-source"), Err(ParseError::InvalidMessage));
    assert_eq!(parse(":nick! PRIVMSG a"), Err(ParseError::InvalidSource));
    assert_eq!(
        parse(":!user@host PRIVMSG a"),
        Err(ParseError::InvalidSource)
    );
    assert_eq!(parse("12"), Err(ParseError::InvalidCommand));
    assert_eq!(parse("A1"), Err(ParseError::InvalidCommand));
    assert_eq!(parse("1234"), Err(ParseError::InvalidCommand));
}

#[test]
fn unsupported_tags_are_rejected_without_exposing_the_line() {
    let err = parse("@token=hunter2;pass=secret PRIVMSG #chan :hello").unwrap_err();
    assert_eq!(err, ParseError::UnsupportedTags);
    let rendered = format!("{err} {err:?}");
    assert!(!rendered.contains("hunter2"));
    assert!(!rendered.contains("secret"));
    assert!(!rendered.contains("hello"));
}

#[test]
fn control_errors_do_not_include_the_payload() {
    let err = Message::parse(b"PASS hunter2\0").unwrap_err();
    assert_eq!(err, ParseError::EmbeddedNul);
    let rendered = format!("{err} {err:?}");
    assert!(!rendered.contains("hunter2"));
    assert!(!rendered.contains("PASS"));
}
