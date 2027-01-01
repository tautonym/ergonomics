#![deny(warnings)]
#![forbid(unsafe_code)]

use std::collections::{BTreeSet, HashSet};
use std::error::Error;
use std::fmt::{self, Debug, Display, Write};
use std::hash::Hash;
use std::str::FromStr;

use ergonomics_reference::adoption::{adapted, original};

#[derive(Debug, Eq, PartialEq)]
enum Outcome {
    Name(String),
    Rejected { details: String, message: String },
}

fn snapshot<T: AsRef<str>, E: Error>(result: Result<T, E>) -> Outcome {
    match result {
        Ok(name) => Outcome::Name(name.as_ref().to_owned()),
        Err(error) => {
            assert!(error.source().is_none());
            Outcome::Rejected {
                details: format!("{error:?}"),
                message: error.to_string(),
            }
        }
    }
}

/// Every scenario exercises both public construction routes in both modules.
fn compare(input: &str) -> Outcome {
    let original = snapshot(original::TlsServerName::new(input));
    assert_eq!(
        original,
        snapshot(adapted::TlsServerName::new(input)),
        "constructor parity for {input:?}"
    );
    assert_eq!(
        original,
        snapshot(input.parse::<original::TlsServerName>()),
        "upstream parse parity for {input:?}"
    );
    assert_eq!(
        original,
        snapshot(input.parse::<adapted::TlsServerName>()),
        "generated parse parity for {input:?}"
    );
    original
}

fn rejected(details: &str, message: &str) -> Outcome {
    Outcome::Rejected {
        details: details.to_owned(),
        message: message.to_owned(),
    }
}

#[path = "adoption/formatting.rs"]
mod formatting;
#[path = "adoption/ownership.rs"]
mod ownership;
#[path = "adoption/traits.rs"]
mod traits;
#[path = "adoption/validation.rs"]
mod validation;
