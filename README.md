# cause

Add `cause` to your `Cargo.toml`. If you're upgrading from 0.1.x, see the
[migration guide](#migrating-from-01x) for breaking changes.

```toml
[dependencies]
cause = "0.2.0"
```

Use `ResultExt` to classify errors as they propagate through `?`. The
original error stays available through `Error::source()`, and `with_cause`
builds the context only on failure.

```rust
use cause::{Cause, ResultExt};

#[derive(Debug)]
enum Kind {
    Read,
    Parse,
}

cause::display_from_debug!(Kind);

fn load(path: &str) -> Result<u32, Cause<Kind>> {
    let text = std::fs::read_to_string(path)
        .with_cause(Kind::Read, || format!("Failed to read {path}"))?;

    text.trim().parse().cause(Kind::Parse)
}
```

For custom descriptions, replace the `Kind` definition and
`display_from_debug!` invocation with the following definition in a project
that uses `thiserror`. The body of `load` stays the same.

```rust,ignore
#[derive(Debug, thiserror::Error)]
enum Kind {
    #[error("File read failed")]
    Read,
    #[error("Invalid number")]
    Parse,
}
```

Choose `cause` when callers need to match on `error.kind()`, for example
to handle read and parse failures differently. For a command-line tool
that reports failures with context and exits, `anyhow` lets you propagate
different error types without defining a shared classification.

## Examples

### Read a port from a configuration file

From the repository root, save a port number such as `8080` in `port.txt`.
Run `cargo run --example config -- port.txt`.
Try a missing file to see how `with_cause` adds the path to the I/O error.
Put `abc` in the file to see the parse error.

### Translate data errors at a service boundary

Run `cargo run --example service` to compare two ways of reporting an
invalid user ID from a stored record.

- Use `.cause()` when callers need the data layer's classification.
  The service error's source is the data error, which holds the parse error.
- Use `.map_kind()` when callers only need the service classification.
  The parse error becomes the service error's direct source.

## Working with errors

Use `error.map_kind(f)` to translate the kind while keeping the context,
source and original location. Wrapping an existing error with `.cause(kind)`
keeps the previous classification in the source chain.

The kind `K` determines the description shown by `Cause<K>`. Implement `Display`
by hand or with `thiserror`, or use `display_from_debug!` to reuse `Debug`.
Using the macro on a type that already implements `Display` causes a conflicting implementation.

Use `kind()` to borrow the classification. Only formatting requires `Display`,
and implementing `Error` requires both `Debug` and `Display`.

Use `{}` to display the kind and optional context. Use `{:#}` to include the
full chain of errors returned by `source()`, separated by `: `.

`Cause::new` and the `ResultExt` methods record the call site in debug and release builds.
Use `location()` to access the file, line and column.

## Examples

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ErrorType {
    InvalidArgumentsError,
    InternalError,
    NotFoundError,
}

cause::display_from_debug!(ErrorType);
use ErrorType::*;
use cause::Cause;
use std::error::Error;

// It creates an instance of `Cause<ErrorType>`
let cause = Cause::new(InternalError);
assert_eq!(cause.to_string(), "InternalError".to_string());
assert!(cause.context().is_none());
assert!(cause.source().is_none());

let http_status_code = match cause.kind() {
    InternalError => 500,
    InvalidArgumentsError => 400,
    NotFoundError => 404,
};
assert_eq!(http_status_code, 500);

// Set the context.
let cause = Cause::new(InvalidArgumentsError).with_context("oops!");
assert_eq!(cause.to_string(), "InvalidArgumentsError: oops!".to_string());
assert_eq!(cause.context(), Some("oops!"));
assert!(cause.source().is_none());

// Attach a lower-level error.
let cause = Cause::new(InternalError).with_source(Cause::new(NotFoundError));
assert_eq!(cause.to_string(), "InternalError");
assert_eq!(format!("{:#}", cause), "InternalError: NotFoundError");
assert!(cause.context().is_none());
assert!(cause.source().is_some());

let error = Cause::new(InternalError).with_context("reading config.toml");
assert_eq!(error.context(), Some("reading config.toml"));
assert_eq!(error.location().file(), file!());
assert_eq!(error.to_string(), "InternalError: reading config.toml");
```

## Migrating from 0.1.x

If your kind only implements `Debug`, add `display_from_debug!` to keep
the variant name as the error description. Skip this macro if your kind
already implements `Display`.

```rust
#[derive(Debug)]
enum Kind {
    Config,
}

cause::display_from_debug!(Kind);

let error = cause::Cause::new(Kind::Config)
    .with_context("reading config.toml")
    .with_source(std::io::Error::other("disk"));
assert_eq!(error.to_string(), "Config: reading config.toml");
assert_eq!(format!("{:#}", error), "Config: reading config.toml: disk");
```

Use `error.kind()` in place of `error.cause()` or `&*error`. The inherent
`cause()` method and the `Deref` implementation have been removed.

Replace `.msg(text)` with `.with_context(text)` and `.src(err)` with
`.with_source(err)`. The new `context()` accessor replaces `message()` and
returns `Option<&str>` instead of `Option<&String>`.

The default `{}` format now shows just the kind and optional context.
Use `{:#}` to include the source chain, or follow `Error::source()` to
inspect each error individually.

`cause!` was deprecated in 0.2.0. Replace it before upgrading to 0.3.0.

| Deprecated call | Replacement |
| --- | --- |
| `cause!(kind)` | `Cause::new(kind)` |
| `cause!(kind, text)` | `Cause::new(kind).with_context(text)` |

Import `cause::Cause` to use the replacements. Both forms preserve the
call site in debug and release builds. Use `error.location()` to read the
file and line that the macro previously appended to the debug message.

`with_source()` now requires `Error + Send + Sync + 'static`. This allows
`Cause<K>` to implement `Send + Sync` when `K` does. If a source lacks
`Sync`, convert it to a thread-safe error before attaching it. If you only
need its text, use `.with_context(err.to_string())`. This keeps the text
but discards the original error type and its source chain.

## Changelog

### Unreleased

- Removed `cause!`. Use `Cause::new(kind)` and chain `.with_context(text)`
  if you need context.

### 0.2.0

**Breaking changes**

- `Cause<K>` now uses `K: Display` for formatting and requires `K: Debug + Display`
  to implement `Error`. Use `display_from_debug!` for kinds that only implement `Debug`.
- `{}` displays the kind and optional context. Use `{:#}` for the full source chain.
- `kind()` replaces the inherent `cause()` method and `Deref`. Use `with_context()`,
  `context() -> Option<&str>` and `with_source()` in place of `msg()`, `message()`
  and `src()`. Sources now require `Sync` in addition to `Send`.
- `cause!` now stores the call site separately from the context in both debug
  and release builds.

**Added**

- `ResultExt::cause()` and `ResultExt::with_cause()` classify failures while
  preserving the original error. The latter computes context only on failure.
- `Cause::map_kind()` changes the classification while preserving the context,
  source and call site.
- `Cause::location()` exposes the file, line and column recorded at creation.

**Deprecated**

- `cause!` is scheduled for removal in 0.3.0. Use `Cause::new(kind)` and
  optionally chain `.with_context(text)`.

### 0.1.2

- Fixed `cause` macro issue that `use cause::Cause` was implicitly required,

### 0.1.1

Following getter methods are added to [Cause].

- `Cause::message()`
- `Cause::cause()`

### 0.1.0

Initial Version

## License

The MIT License (MIT)

Copyright (c) 2021 msr1k
