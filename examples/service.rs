use cause::{Cause, ResultExt};
use std::error::Error;
use std::num::ParseIntError;

#[derive(Debug)]
enum DataKind {
    InvalidUserId,
}

#[derive(Debug)]
enum ServiceKind {
    LoadUser,
}

cause::display_from_debug!(DataKind);
cause::display_from_debug!(ServiceKind);

fn read_user_id(stored: &str) -> Result<u32, Cause<DataKind>> {
    stored.parse().cause(DataKind::InvalidUserId)
}

fn main() {
    let stored = "invalid";

    let wrapped = read_user_id(stored)
        .cause(ServiceKind::LoadUser)
        .unwrap_err();
    println!("Wrapped: {wrapped:#}");
    assert!(wrapped.source().unwrap().is::<Cause<DataKind>>());

    let mapped = read_user_id(stored)
        .map_err(|error| error.map_kind(|_| ServiceKind::LoadUser))
        .unwrap_err();
    println!("Mapped: {mapped:#}");
    assert!(mapped.source().unwrap().is::<ParseIntError>());
}
