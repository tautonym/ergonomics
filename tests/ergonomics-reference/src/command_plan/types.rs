/// A complete validated plan, ready for an application to dispatch.
#[derive(Debug, PartialEq, Eq)]
pub struct CommandPlan<'scope> {
    scope: &'scope str,
    commands: Vec<String>,
}

impl<'scope> CommandPlan<'scope> {
    pub(super) fn new(scope: &'scope str, commands: Vec<String>) -> Self {
        Self { scope, commands }
    }

    /// The original scope, borrowed without allocation or normalization.
    pub fn scope(&self) -> &'scope str {
        self.scope
    }

    /// Commands in their original iteration order.
    pub fn commands(&self) -> &[String] {
        &self.commands
    }
}

/// Why a complete command plan could not be prepared.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum PlanError {
    /// The scope contains no non-whitespace text.
    #[error("command scope must not be blank")]
    BlankScope,
    /// A plan cannot admit any commands with a zero limit.
    #[error("command limit must be positive")]
    ZeroLimit,
    /// No commands were supplied.
    #[error("command plan must not be empty")]
    EmptyPlan,
    /// Iteration produced more commands than the configured limit.
    #[error("command plan exceeds limit {limit}")]
    TooManyCommands {
        /// The maximum accepted command count.
        limit: usize,
    },
    /// An encoder returned no non-whitespace text.
    #[error("command {index} must not be blank")]
    BlankCommand {
        /// Zero-based position in the input sequence.
        index: usize,
    },
}
