//! A real Rafter module before and after focused trait generation.
//!
//! Both modules expose the same TLS server-name constructor, conversions,
//! canonical values, and structured errors. The original module is compiled
//! directly from an unchanged, pinned upstream source file.
//! The nested [`timeouts`] reference compares another complete upstream module,
//! using checked named construction and defaultable validated groups.

/// The complete, unmodified upstream module.
///
/// Formatting is skipped here to preserve the upstream bytes and Git blob
/// identity. No wrapper or replacement validator is used.
#[rustfmt::skip]
#[path = "../../../upstream/rafter-transport/crates/rafter-transport-tls/src/endpoint/name.rs"]
pub mod original;

/// The same module using `Value`, `Display`, and `Error` derives.
pub mod adapted;

/// Named construction and whole-group defaults for Rafter's timeout module.
pub mod timeouts;

/// Exact byte counts with retained const arithmetic and conversion policies.
pub mod byte_count;
