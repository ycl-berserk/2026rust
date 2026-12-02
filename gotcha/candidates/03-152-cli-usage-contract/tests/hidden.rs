use task::{parse, usage, Flag, ParseError};

fn flag<'a>(
    name: &'a str,
    required: bool,
    default: Option<&'a str>,
    group: Option<u8>,
) -> Flag<'a> {
    Flag {
        name,
        required,
        default,
        exclusive: group,
    }
}

#[test]
fn defaults_and_help_agree_on_omission() {
    let flags = [
        flag("input", true, None, None),
        flag("format", true, Some("text"), None),
        flag("out", false, None, None),
    ];
    assert_eq!(
        usage(&flags),
        "--input <VALUE> [--format <VALUE>] [--out <VALUE>]"
    );
    assert_eq!(
        parse(&flags, &[("input", "a")]),
        Ok(vec![Some("a"), Some("text"), None])
    );
    assert_eq!(parse(&flags, &[]), Err(ParseError::Missing("input")));
}

#[test]
fn explicit_group_member_suppresses_only_its_group_defaults() {
    let flags = [
        flag("first", false, Some("a"), Some(0)),
        flag("second", false, Some("b"), Some(0)),
        flag("third", false, Some("c"), Some(1)),
    ];
    assert_eq!(
        parse(&flags, &[]),
        Ok(vec![Some("a"), Some("b"), Some("c")])
    );
    assert_eq!(
        parse(&flags, &[("second", "")]),
        Ok(vec![None, Some(""), Some("c")])
    );
}

#[test]
fn conflict_reports_user_order() {
    let flags = [
        flag("first", false, None, Some(1)),
        flag("second", false, None, Some(1)),
    ];
    assert_eq!(
        parse(&flags, &[("second", "x"), ("first", "y"), ("unknown", "z")]),
        Err(ParseError::Conflict {
            earlier: "second",
            later: "first"
        })
    );
}

#[test]
fn duplicate_precedes_conflict_and_missing() {
    let flags = [
        flag("must", true, None, None),
        flag("option", false, None, Some(3)),
    ];
    assert_eq!(
        parse(&flags, &[("option", ""), ("option", "x"), ("unknown", "y")]),
        Err(ParseError::Duplicate("option"))
    );
    assert_eq!(
        parse(&flags, &[("unknown", "x")]),
        Err(ParseError::Unknown("unknown"))
    );
}

#[test]
fn returns_borrowed_values_in_declaration_order() {
    let fallback = String::from("this is the default");
    let explicit = String::from("this is explicit");
    let flags = [
        flag("default", true, Some(&fallback), None),
        flag("value", true, None, None),
    ];
    let result = parse(&flags, &[("value", &explicit)]).unwrap();
    assert!(std::ptr::eq(result[0].unwrap(), fallback.as_str()));
    assert!(std::ptr::eq(result[1].unwrap(), explicit.as_str()));
    assert_eq!(usage(&[]), "");
    assert_eq!(parse(&[], &[]), Ok(vec![]));
}
