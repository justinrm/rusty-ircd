use rusty_ircd_protocol::{CaseMapping, canonical, equivalent};

#[test]
fn ascii_letters_match_and_rfc1459_extras_do_not() {
    let mapping = CaseMapping::Ascii;
    assert!(equivalent(mapping, "Nick", "nick"));
    assert!(equivalent(mapping, "NICK", "nick"));
    assert!(equivalent(mapping, "", ""));
    assert!(!equivalent(mapping, "nick", "nick2"));
    assert!(!equivalent(mapping, "[", "{"));
    assert!(!equivalent(mapping, "]", "}"));
    assert!(!equivalent(mapping, "\\", "|"));
    assert!(!equivalent(mapping, "~", "^"));
    assert!(!equivalent(mapping, "foo[bar]", "foo{bar}"));
}

#[test]
fn non_ascii_is_not_casefolded() {
    let mapping = CaseMapping::Ascii;
    assert!(!equivalent(mapping, "Ä", "ä"));
    assert!(equivalent(mapping, "Ä", "Ä"));
    assert!(equivalent(mapping, "FooÄ", "fooÄ"));
    assert!(!equivalent(mapping, "FooÄ", "fooä"));
    assert!(!equivalent(mapping, "é", "É"));
}

#[test]
fn canonical_key_folds_ascii_only_and_leaves_the_display_form() {
    let display = String::from("NickÄ");
    let key = canonical(CaseMapping::Ascii, &display);
    assert_eq!(display, "NickÄ");
    assert_eq!(key, "nickÄ");
    assert_eq!(canonical(CaseMapping::Ascii, "already"), "already");
}
