use cause::cause;

#[derive(Debug)]
enum ErrorType {
    SomeError,
    AnotherError,
}

#[test]
fn one_argument_macro_test() {
    let (call_line, cause) = (line!(), cause!(ErrorType::SomeError));
    if cfg!(debug_assertions) { // $ cargo test
        assert_eq!(
            format!("{}", cause),
            format!("SomeError: [{}:{}]", file!(), call_line)
        );
    } else {                    // $ cargo test --release
        assert_eq!(
            format!("{}", cause),
            "SomeError".to_string()
        );
    }
}

#[test]
fn two_argument_macro_test() {
    let (call_line, cause) = (line!(), cause!(ErrorType::AnotherError, "Something went wrong!"));
    if cfg!(debug_assertions) { // $ cargo test
        assert_eq!(
            format!("{}", cause),
            format!("AnotherError: Something went wrong! [{}:{}]", file!(), call_line)
        );
    } else {                    // $ cargo test --release
        assert_eq!(
            format!("{}", cause),
            "AnotherError: Something went wrong!".to_string()
        );
    }
}
