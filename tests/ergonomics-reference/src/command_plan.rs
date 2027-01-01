//! Prepare a validated command plan through named iterator and callback inputs.
//!
//! Plans borrow their scope and own their encoded commands. Preparing a plan
//! dispatches nothing; iterator and encoder effects remain the caller's own.
//!
//! ```
//! use ergonomics_reference::command_plan::prepare_builder;
//! let plan = prepare_builder::<u16>()
//!     .scope("events")
//!     .commands([1, 2])
//!     .encode(|id| format!("publish-{id}"))
//!     .call()?;
//! assert_eq!(plan.scope(), "events");
//! assert_eq!(plan.commands(), ["publish-1", "publish-2"]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::future::Future;

mod types;
pub use types::{CommandPlan, PlanError};

/// Default maximum command count for a named preparation call.
pub const DEFAULT_LIMIT: usize = 8;

/// Validate scope, limit, and encoded commands before returning a complete plan.
///
/// Blank scopes and zero limits reject before iterator conversion. At most
/// `limit + 1` items are consumed; the excess item is rejected before encoding.
/// A rejected plan does not roll back the caller's iterator or encoder effects.
#[ergonomics::builder]
pub fn prepare<'scope, T>(
    scope: &'scope str,
    commands: impl IntoIterator<Item = T>,
    mut encode: impl FnMut(T) -> String,
    #[builder(default = DEFAULT_LIMIT)] limit: usize,
) -> Result<CommandPlan<'scope>, PlanError> {
    if scope.trim().is_empty() {
        return Err(PlanError::BlankScope);
    }
    if limit == 0 {
        return Err(PlanError::ZeroLimit);
    }
    let mut encoded = Vec::new();
    for command in commands {
        if encoded.len() == limit {
            return Err(PlanError::TooManyCommands { limit });
        }
        let command = encode(command);
        if command.trim().is_empty() {
            return Err(PlanError::BlankCommand {
                index: encoded.len(),
            });
        }
        encoded.push(command);
    }
    if encoded.is_empty() {
        return Err(PlanError::EmptyPlan);
    }
    Ok(CommandPlan::new(scope, encoded))
}

/// Await a caller-supplied prerequisite, then prepare a command plan.
///
/// Before the prerequisite completes, no iterator conversion or encoding runs.
/// Cancellation keeps the supplied future's ordinary effects and drop behavior.
#[ergonomics::builder]
pub async fn prepare_after<'scope, T>(
    ready: impl Future<Output = ()>,
    scope: &'scope str,
    commands: impl IntoIterator<Item = T>,
    encode: impl FnMut(T) -> String,
    #[builder(default = DEFAULT_LIMIT)] limit: usize,
) -> Result<CommandPlan<'scope>, PlanError> {
    ready.await;
    prepare(scope, commands, encode, limit)
}
