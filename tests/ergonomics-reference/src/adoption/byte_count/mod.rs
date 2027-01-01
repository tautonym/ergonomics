//! A complete fixed-width value module from `zsumz/bytebudget`.
//!
//! The two implementations expose the same tuple value, const operations,
//! exact conversions, and conversion error. Only the adapted module generates
//! the existing `From<u64>`, `Display`, and `Error` implementations.

/// The complete upstream module, compiled without source changes.
///
/// Its four negative doctests import the external `bytebudget` crate. Exclude
/// this import only while collecting doctests so missing external imports do
/// not masquerade as behavioral evidence. Normal library builds and runtime
/// tests compile this module. Eight separate compiler fixtures check the real
/// forbidden operations on both implementations through their local imports.
#[cfg(not(doctest))]
#[rustfmt::skip]
#[path = "../../../../upstream/bytebudget/src/count.rs"]
pub mod original;

/// The same complete module with focused value and error generation.
pub mod adapted;
