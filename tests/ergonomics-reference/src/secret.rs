//! A generic value with a fixed Debug representation.
//!
//! The wrapper controls Debug only. Reading the value is an explicit caller
//! operation; storage, serialization, and destruction retain ordinary Rust behavior.
//!
//! ```
//! use ergonomics_reference::secret::Secret;
//!
//! struct Credential;
//! let secret = Secret::new(Credential);
//! assert_eq!(format!("{secret:?}"), "Secret(\"[redacted]\")");
//! let _: Credential = secret.into_inner();
//! ```

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Secret<T: ?Sized>(#[debug(redact)] T);

impl<T> Secret<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T: ?Sized> Secret<T> {
    pub fn expose(&self) -> &T {
        &self.0
    }
}
