//! Construct a validated route table with named conversion, iterator, and policy inputs.
//!
//! The table owns its namespace and borrows its exact route names. Construction
//! dispatches no traffic; caller conversions, iteration, and policy keep their effects.
//!
//! ```
//! use ergonomics_reference::route_table::RouteTable;
//! let table = RouteTable::builder()
//!     .namespace("services")
//!     .routes([("api", 8080), ("admin", 9090)])
//!     .allow(|name| !name.starts_with('_'))
//!     .build()?;
//! assert_eq!(table.namespace(), "services");
//! assert_eq!(table.port("api"), Some(8080));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::collections::BTreeMap;

mod error;
pub use error::RouteError;

/// An immutable, validated routing configuration.
#[derive(Debug, PartialEq, Eq)]
pub struct RouteTable<'route> {
    namespace: String,
    routes: BTreeMap<&'route str, u16>,
}

#[ergonomics::builder]
impl<'route> RouteTable<'route> {
    /// Default maximum number of routes admitted by a builder.
    pub const DEFAULT_CAPACITY: usize = 8;

    /// Convert and validate configuration before returning a complete table.
    ///
    /// Namespace conversion precedes namespace and capacity checks; those
    /// checks precede iterator conversion. Each route checks capacity, name,
    /// port, and duplication before invoking the caller's policy. At most
    /// `capacity + 1` routes are consumed; caller effects are not rolled back.
    #[builder]
    pub fn new(
        namespace: impl Into<String>,
        routes: impl IntoIterator<Item = (&'route str, u16)>,
        mut allow: impl FnMut(&'route str) -> bool,
        #[builder(default = Self::DEFAULT_CAPACITY)] capacity: usize,
    ) -> Result<Self, RouteError> {
        let namespace = namespace.into();
        if namespace.trim().is_empty() {
            return Err(RouteError::BlankNamespace);
        }
        if capacity == 0 {
            return Err(RouteError::ZeroCapacity);
        }
        let mut entries = BTreeMap::new();
        for (name, port) in routes {
            let index = entries.len();
            if index == capacity {
                return Err(RouteError::CapacityExceeded { capacity });
            }
            if name.trim().is_empty() {
                return Err(RouteError::BlankRoute { index });
            }
            if port == 0 {
                return Err(RouteError::ZeroPort { index });
            }
            if entries.contains_key(name) {
                return Err(RouteError::DuplicateRoute { index });
            }
            if !allow(name) {
                return Err(RouteError::DeniedRoute { index });
            }
            entries.insert(name, port);
        }
        if entries.is_empty() {
            return Err(RouteError::EmptyTable);
        }
        Ok(Self {
            namespace,
            routes: entries,
        })
    }

    /// The owned namespace, preserved without trimming or normalization.
    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    /// The exact borrowed route names and their nonzero ports, sorted by name.
    pub fn routes(&self) -> &BTreeMap<&'route str, u16> {
        &self.routes
    }

    /// Look up a route by its exact name.
    pub fn port(&self, name: &str) -> Option<u16> {
        self.routes.get(name).copied()
    }
}
