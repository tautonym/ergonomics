//! Explicit shape validation and borrowed outbound projection.

use super::{DecisionCode, DecisionDecodeError, DecisionView};
use crate::consumer::Decision;

/// Decode a decision's text code and optional reason.
///
/// Unknown codes are rejected before payload shape is considered. Acknowledge
/// requires None; Retry and Reject require Some, including an empty or entirely
/// whitespace reason. Successful payload decisions own the exact reason bytes.
/// Rejected inputs allocate no owned reason and produce no consumer effects.
pub fn decode_decision<'a>(
    value: &'a str,
    reason: Option<&'a str>,
) -> Result<Decision, DecisionDecodeError<'a>> {
    let code = value
        .parse::<DecisionCode>()
        .map_err(|cause| DecisionDecodeError::UnknownCode { value, cause })?;

    match (code, reason) {
        (DecisionCode::Acknowledge, None) => Ok(Decision::Ack),
        (DecisionCode::Acknowledge, Some(_)) => Err(DecisionDecodeError::UnexpectedReason { code }),
        (DecisionCode::Retry, Some(reason)) => Ok(Decision::Retry(reason.to_owned())),
        (DecisionCode::Reject, Some(reason)) => Ok(Decision::Reject(reason.to_owned())),
        (code, None) => Err(DecisionDecodeError::MissingReason { code }),
    }
}

/// Borrow an outbound canonical code and exact reason from a consumer decision.
pub fn decision_view(decision: &Decision) -> DecisionView<'_> {
    let (code, reason) = match decision {
        Decision::Ack => (DecisionCode::Acknowledge, None),
        Decision::Retry(reason) => (DecisionCode::Retry, Some(reason.as_str())),
        Decision::Reject(reason) => (DecisionCode::Reject, Some(reason.as_str())),
    };
    DecisionView { code, reason }
}
