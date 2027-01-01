struct Source;
impl Source {
    #[track_caller]
    fn caller(&self) -> &'static std::panic::Location<'static> {
        std::panic::Location::caller()
    }
    fn value(&self) -> u8 {
        7
    }
}
pub struct Public {
    inner: Source,
}
#[ergonomics::delegate(to = inner)]
impl Public {
    /// The caller still reaches the inner tracked operation.
    #[track_caller]
    pub fn caller(&self) -> &'static std::panic::Location<'static>;
    #[must_use]
    #[inline]
    #[delegate(method = value)]
    pub fn selected(&self) -> u8;
}

#[test]
fn track_caller_retains_the_external_call_site() {
    let handle = Public { inner: Source };
    let line = line!() + 1;
    let location = handle.caller();
    assert_eq!(location.line(), line);
    assert_eq!(location.file(), file!());
}

#[test]
fn visibility_names_and_receivers_keep_the_authored_function_types() {
    let method: fn(&Public) -> u8 = Public::selected;
    assert_eq!(method(&Public { inner: Source }), 7);
}
