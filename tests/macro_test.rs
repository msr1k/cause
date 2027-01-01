#[derive(Debug)]
enum ErrorType {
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
