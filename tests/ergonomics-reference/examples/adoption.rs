//! The same consumer code against the pinned and generated implementations.

#![deny(warnings)]
#![forbid(unsafe_code)]

use std::error::Error;

use ergonomics_reference::adoption::{adapted, original};

fn original_call_site(input: &str) -> Result<String, original::TlsServerNameError> {
    let name = original::TlsServerName::new(input)?;
    let parsed: original::TlsServerName = input.parse()?;
    assert_eq!(name, parsed);
    assert_eq!(name.as_str(), name.as_ref());
    Ok(name.to_string())
}

fn adapted_call_site(input: &str) -> Result<String, adapted::TlsServerNameError> {
    let name = adapted::TlsServerName::new(input)?;
    let parsed: adapted::TlsServerName = input.parse()?;
    assert_eq!(name, parsed);
    assert_eq!(name.as_str(), name.as_ref());
    Ok(name.to_string())
}

fn main() -> Result<(), Box<dyn Error>> {
    for input in ["NODE-A.Example", "2001:0DB8::1", "127.0.0.1"] {
        let before = original_call_site(input)?;
        let after = adapted_call_site(input)?;
        assert_eq!(before, after);
        println!("{input:?} -> original={before:?}, adapted={after:?}");
    }

    let before = original_call_site("node_.example").unwrap_err();
    let after = adapted_call_site("node_.example").unwrap_err();
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
    assert_eq!(before.to_string(), after.to_string());
    assert!(before.source().is_none());
    assert!(after.source().is_none());
    println!("Both reject node_.example: {after}");

    let name = adapted::TlsServerName::new("NODE-A.Example")?;
    let clone = name.clone();
    assert!(std::ptr::eq(name.as_str(), clone.as_str()));
    println!("Clone shares the canonical string: {clone}");
    Ok(())
}
