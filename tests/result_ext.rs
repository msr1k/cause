use cause::{Cause, ResultExt};
use std::error::Error;
use std::io;

#[derive(Debug)]
enum Kind {
    Read,
    Parse,
}

cause::display_from_debug!(Kind);

#[test]
fn success_skips_context() {
    let value = Ok::<_, io::Error>(42).cause(Kind::Read).unwrap();
    assert_eq!(value, 42);
    let value = Ok::<_, io::Error>(42)
        .with_cause(Kind::Read, || -> String { panic!("unexpected context") })
        .unwrap();
    assert_eq!(value, 42);
}

#[test]
fn cause_preserves_parse_error_and_call_site() {
    let line = line!() + 1;
    let error = "x".parse::<u32>().cause(Kind::Parse).unwrap_err();
    assert!(matches!(error.kind(), Kind::Parse));
    assert_eq!(error.context(), None);
    assert!(error.source().unwrap().is::<std::num::ParseIntError>());
    assert_eq!(error.location().file(), file!());
    assert_eq!(error.location().line(), line);
}

#[test]
fn with_cause_records_context_and_call_site() {
    let result = Err::<(), _>(io::Error::other("disk"));
    let path = String::from("config.toml");
    let line = line!() + 1;
    let error = result.with_cause(Kind::Read, || path).unwrap_err();
    assert!(matches!(error.kind(), Kind::Read));
    assert_eq!(error.context(), Some("config.toml"));
    assert!(error.source().unwrap().is::<io::Error>());
    assert_eq!(error.location().file(), file!());
    assert_eq!(error.location().line(), line);
}

#[test]
fn map_kind_changes_only_the_classification() {
    let error = Cause::new(Kind::Read)
        .with_context("config.toml")
        .with_source(io::Error::other("disk"));
    let location = error.location();
    let source = error.source().unwrap().downcast_ref::<io::Error>().unwrap() as *const _;
    let mapped = error.map_kind(|kind| match kind {
        Kind::Read => "Configuration error",
        Kind::Parse => "Invalid value",
    });

    assert_eq!(mapped.to_string(), "Configuration error: config.toml");
    assert_eq!(mapped.context(), Some("config.toml"));
    let mapped_source = mapped
        .source()
        .unwrap()
        .downcast_ref::<io::Error>()
        .unwrap();
    assert!(std::ptr::eq(source, mapped_source));
    assert_eq!(mapped.location(), location);
}
