#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::adoption::byte_count::original::{ByteCount, ByteCountOverflow};

/// Reserve a small framing allowance without changing the upstream value module.
pub fn available_after(
    limit: ByteCount,
    queued: ByteCount,
    incoming: usize,
) -> Result<Option<ByteCount>, ByteCountOverflow> {
    let headroom = 8_u64;
    let incoming = ByteCount::try_from(incoming)?;
    let Some(occupied) = queued
        .checked_add(incoming)
        .and_then(|bytes| bytes.checked_add(ByteCount::from(headroom)))
    else {
        return Ok(None);
    };
    Ok(limit.checked_sub(occupied))
}

mod behavior;
