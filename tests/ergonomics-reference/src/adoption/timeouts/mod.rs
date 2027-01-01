//! Rafter's complete timeout module with named construction and field defaults.
//!
//! Both versions retain checked I/O and runtime constructors, exact defaults,
//! validation order, error information, and the aggregate's const API. The
//! adapted builders name all required constructor inputs. Only the aggregate
//! builder defaults its complete, independently validated timeout groups.

/// The complete, unmodified timeout module and its aggregate child.
///
/// The one external `EndpointBook::refresh` rustdoc reference belongs to the
/// full upstream crate. Keep that original text without inventing a context
/// type or suppressing documentation diagnostics in the adapted module.
#[allow(
    rustdoc::broken_intra_doc_links,
    reason = "the pinned module links to EndpointBook::refresh outside its std-only snapshot"
)]
#[rustfmt::skip]
#[path = "../../../../upstream/rafter-transport-timeouts/timeouts.rs"]
pub mod original;

/// The same complete module using checked Builder and field Default generation.
pub mod adapted;
