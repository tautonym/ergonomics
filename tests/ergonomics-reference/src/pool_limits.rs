//! Checked construction and fluent updates preserve a pool's capacity bounds.

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum LimitsError {
    #[error("maximum connections must be positive")]
    ZeroMaximum,
    #[error("minimum idle {minimum} exceeds maximum connections {maximum}")]
    MinimumExceedsMaximum { minimum: u16, maximum: u16 },
}

/// The domain result shared by positional and named construction.
pub type LimitsResult<T> = Result<T, LimitsError>;

/// Each generated setter checks its input against the other current limit.
#[derive(Debug, ergonomics::Access, ergonomics::With)]
pub struct PoolLimits {
    #[get(copy)]
    #[with(validate_with_owner = Self::check_min_idle, error = LimitsError)]
    min_idle: u16,
    #[get(copy)]
    #[with(validate_with_owner = Self::check_max_connections, error = LimitsError)]
    max_connections: u16,
}

#[ergonomics::builder]
impl PoolLimits {
    #[builder]
    pub fn new(max_connections: u16, #[builder(default = 0)] min_idle: u16) -> LimitsResult<Self> {
        check_pair(min_idle, max_connections)?;
        Ok(Self {
            min_idle,
            max_connections,
        })
    }

    fn check_min_idle(&self, candidate: &u16) -> Result<(), LimitsError> {
        check_pair(*candidate, self.max_connections)
    }

    fn check_max_connections(&self, candidate: &u16) -> Result<(), LimitsError> {
        check_pair(self.min_idle, *candidate)
    }
}

fn check_pair(minimum: u16, maximum: u16) -> Result<(), LimitsError> {
    if maximum == 0 {
        Err(LimitsError::ZeroMaximum)
    } else if minimum > maximum {
        Err(LimitsError::MinimumExceedsMaximum { minimum, maximum })
    } else {
        Ok(())
    }
}
