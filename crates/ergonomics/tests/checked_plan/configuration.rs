#[derive(Debug, PartialEq, Eq, ergonomics::Default, ergonomics::Access)]
pub struct Limits {
    #[default(3)]
    #[get(copy)]
    attempts: u32,
    #[default(16)]
    #[get(copy)]
    batch_size: usize,
}

impl Limits {
    pub fn new(attempts: u32, batch_size: usize) -> Self {
        Self {
            attempts,
            batch_size,
        }
    }
}

#[derive(Debug, PartialEq, Eq, ergonomics::Access, ergonomics::Display)]
#[display("{endpoint}: {capacity} queued")]
pub struct Plan {
    #[get(deref)]
    endpoint: String,
    #[get(copy)]
    capacity: usize,
    #[get]
    limits: Limits,
    #[get]
    label: Option<String>,
}

#[ergonomics::builder]
impl Plan {
    #[builder]
    pub fn new(
        #[builder(into)] endpoint: String,
        capacity: usize,
        #[builder(default)] limits: Limits,
        #[builder(into)] label: Option<String>,
    ) -> Result<Self, PlanError> {
        if endpoint.is_empty() {
            return Err(PlanError::EmptyEndpoint);
        }
        if limits.attempts == 0 || limits.batch_size == 0 {
            return Err(PlanError::ZeroLimit);
        }
        if capacity < limits.batch_size {
            return Err(PlanError::InsufficientCapacity {
                capacity,
                minimum: limits.batch_size,
            });
        }
        Ok(Self {
            endpoint,
            capacity,
            limits,
            label,
        })
    }
}

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum PlanError {
    #[error("endpoint must not be empty")]
    EmptyEndpoint,
    #[error("attempts and batch size must be positive")]
    ZeroLimit,
    #[error("capacity {capacity} is below batch size {minimum}")]
    InsufficientCapacity { capacity: usize, minimum: usize },
}
