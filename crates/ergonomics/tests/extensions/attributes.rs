use std::panic::Location;

#[ergonomics::extension(ObservedTextExt)]
#[doc = "A group with documented observation methods."]
impl String {
    #[doc = "The caller remains visible across trait dispatch."]
    #[track_caller]
    #[inline(never)]
    fn called_at(&self) -> &'static Location<'static> {
        Location::caller()
    }

    #[must_use = "inspect the observed value"]
    #[inline]
    fn observed_size(&self) -> usize {
        self.len()
    }

    #[deprecated(note = "use observed_size instead")]
    fn legacy_size(&self) -> usize {
        self.len()
    }

    #[allow(non_snake_case)]
    #[cold]
    fn observedValue(&self) -> usize {
        self.len() + 1
    }
}

#[test]
fn caller_tracking_keeps_the_external_location_for_static_and_dynamic_dispatch() {
    let text = String::from("observe");
    let method_line = line!() + 1;
    let method = text.called_at();
    let explicit_line = line!() + 1;
    let explicit = ObservedTextExt::called_at(&text);
    let dynamic: &dyn ObservedTextExt = &text;
    let dynamic_line = line!() + 1;
    let via_dynamic = dynamic.called_at();
    for (location, line) in [
        (method, method_line),
        (explicit, explicit_line),
        (via_dynamic, dynamic_line),
    ] {
        assert_eq!(location.file(), file!());
        assert_eq!(location.line(), line);
    }
}

#[test]
#[allow(deprecated)]
fn declaration_and_implementation_attributes_reach_their_intended_sites() {
    let text = String::from("observe");
    assert_eq!(text.observed_size(), 7);
    assert_eq!(text.legacy_size(), 7);
    assert_eq!(text.observedValue(), 8);
    assert_eq!(ObservedTextExt::legacy_size(&text), 7);
}
