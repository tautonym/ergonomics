/// Why a complete route table could not be constructed.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum RouteError {
    /// Namespace conversion produced no non-whitespace text.
    #[error("route namespace must not be blank")]
    BlankNamespace,
    /// A table cannot admit routes with zero capacity.
    #[error("route capacity must be positive")]
    ZeroCapacity,
    /// No routes were supplied.
    #[error("route table must not be empty")]
    EmptyTable,
    /// Iteration exceeded the permitted route count.
    #[error("route table exceeds capacity {capacity}")]
    CapacityExceeded {
        /// The maximum number of admitted routes.
        capacity: usize,
    },
    /// A route name contains no non-whitespace text.
    #[error("route {index} has a blank name")]
    BlankRoute {
        /// Zero-based input position.
        index: usize,
    },
    /// A route uses port zero.
    #[error("route {index} has port zero")]
    ZeroPort {
        /// Zero-based input position.
        index: usize,
    },
    /// An earlier route used the exact same name.
    #[error("route {index} duplicates an earlier name")]
    DuplicateRoute {
        /// Zero-based input position.
        index: usize,
    },
    /// The caller's policy rejected a valid, unique route.
    #[error("route {index} was denied by policy")]
    DeniedRoute {
        /// Zero-based input position.
        index: usize,
    },
}
