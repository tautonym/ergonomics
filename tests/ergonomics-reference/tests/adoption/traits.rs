//! Traits scenarios.

use super::*;

#[test]
fn public_thread_safety_and_standard_trait_bounds_still_compile() {
    fn name<T, E>()
    where
        T: Clone + Debug + Display + Eq + Hash + Ord + AsRef<str> + FromStr<Err = E>,
        T: Send + Sync + 'static,
        E: Error + Clone + Eq + Send + Sync + 'static,
    {
    }

    name::<original::TlsServerName, original::TlsServerNameError>();
    name::<adapted::TlsServerName, adapted::TlsServerNameError>();
}
