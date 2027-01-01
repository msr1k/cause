#[derive(Debug)]
enum ErrorType {
    SomeError,
    AnotherError,
}

cause::display_from_debug!(ErrorType);

#[test]
fn display_from_debug_uses_variant_name() {
    #[derive(Debug)]
    enum Kind {
        Config,
    }
    cause::display_from_debug!(Kind);

    let err = cause::Cause::new(Kind::Config);
    assert_eq!(err.to_string(), "Config");
    assert_eq!(err.with_context("Failed to read config.toml").to_string(), "Config: Failed to read config.toml");
}

#[test]
#[allow(deprecated)]
fn one_argument_macro_test() {
    let (line, error) = (line!(), cause::cause!(ErrorType::SomeError));
    assert_eq!(error.location().file(), file!());
    assert_eq!(error.location().line(), line);
    assert_eq!(error.context(), None);
    assert_eq!(error.to_string(), "SomeError");
}

#[test]
#[allow(deprecated)]
fn macro_preserves_context_and_location() {
    let (line, error) = (line!(), cause::cause!(ErrorType::AnotherError, "oops"));
    assert_eq!(error.location().file(), file!());
    assert_eq!(error.location().line(), line);
    assert_eq!(error.context(), Some("oops"));
    assert_eq!(error.to_string(), "AnotherError: oops");
}

#[test]
fn builders_preserve_creation_location() {
    use std::error::Error;

    let (line, error) = (line!(), cause::Cause::new(ErrorType::AnotherError));
    let error = error.with_context("oops");
    assert_eq!(error.context(), Some("oops"));
    assert_eq!(error.location().file(), file!());
    assert_eq!(error.location().line(), line);

    let error = error.with_source(std::io::Error::other("disk"));
    assert_eq!(error.location().line(), line);
    assert_eq!(error.source().unwrap().to_string(), "disk");
    assert_eq!(format!("{:#}", error), "AnotherError: oops: disk");
}
