//! Explicit application text codes for the existing consumer decisions.
//!
//! This adapter accepts exact canonical codes and declared aliases. It validates
//! the code before checking the reason's shape, then allocates an owned reason
//! only for a successful retry or rejection. Unknown input stays borrowed in the
//! contextual error. Outbound views borrow the existing decision's reason and
//! always expose the canonical code.
//!
//! This is an application text convention, not a Kafka wire format or client.
//! Decoding does not call a handler, route an output, or persist a checkpoint.
//! Applications choose whether to decode a complete input batch before invoking
//! the existing consumer. No case folding, trimming, or fallback is inferred.
//!
//! ```
//! use ergonomics_reference::consumer::Decision;
//! use ergonomics_reference::decision_protocol::{decode_decision, decision_view};
//!
//! let decision = decode_decision("retry-later", Some("  upstream busy  "))?;
//! assert_eq!(decision, Decision::Retry("  upstream busy  ".into()));
//! let view = decision_view(&decision);
//! assert_eq!(view.code().as_str(), "retry");
//! assert_eq!(view.reason(), Some("  upstream busy  "));
//! assert!(decode_decision("ACK", None).is_err());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use ergonomics::{Access, EnumCode};

mod adapters;
mod errors;

pub use adapters::{decision_view, decode_decision};
pub use errors::DecisionDecodeError;

/// The application-level spelling for one consumer decision.
///
/// Each emitted code is explicit. Aliases are accepted only on input; changing a
/// Rust variant's name does not change the declared text. Clone and Copy are
/// authored here because these tags carry no payload; EnumCode infers neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumCode)]
#[code(display, from_str)]
pub enum DecisionCode {
    /// The handler completed the delivery.
    #[code("ack", alias = "accepted")]
    Acknowledge,
    /// Retain the delivery for another attempt under the consumer's policy.
    #[code("retry", alias = "retry-later")]
    Retry,
    /// Return the delivery to the caller for dead-letter routing.
    #[code("reject", alias = "dead-letter")]
    Reject,
}

/// An allocation-free view of an existing owned consumer decision.
///
/// The code is a small copied tag. The reason, when present, borrows the original
/// String's bytes for the duration of the decision borrow. Rendering the code
/// with `as_str` returns its canonical static literal, never an input alias.
#[derive(Debug, Access)]
pub struct DecisionView<'a> {
    /// Canonical decision tag, with Copy selected explicitly on the enum.
    #[get(copy)]
    code: DecisionCode,
    /// Exact existing reason bytes; no trimming, allocation, or clone.
    #[get(copy)]
    reason: Option<&'a str>,
}
