use std::panic::Location;

struct Marker;

#[ergonomics::method]
#[track_caller]
#[inline(never)]
fn called_at(_marker: &Marker) -> &'static Location<'static> {
    Location::caller()
}

#[ergonomics::method]
#[doc = "A documented return value."]
#[must_use = "read the observed value"]
#[inline]
fn value(_marker: &Marker) -> u8 {
    7
}

#[ergonomics::method]
#[deprecated(note = "use value instead")]
fn legacy(marker: &Marker) -> u8 {
    value(marker)
}

#[ergonomics::method]
#[allow(non_snake_case)]
#[cold]
fn observedValue(_marker: &Marker) -> u8 {
    11
}

#[test]
fn track_caller_reports_the_external_callsite_through_both_routes() {
    let marker = Marker;
    let method_line = line!() + 1;
    let method = marker.called_at();
    let direct_line = line!() + 1;
    let direct = called_at(&marker);
    assert_eq!(method.file(), file!());
    assert_eq!(direct.file(), file!());
    assert_eq!(method.line(), method_line);
    assert_eq!(direct.line(), direct_line);
}

#[test]
#[allow(deprecated)]
fn supported_attributes_keep_both_entrypoints_usable() {
    let marker = Marker;
    assert_eq!(marker.value(), value(&marker));
    assert_eq!(marker.legacy(), legacy(&marker));
    assert_eq!(marker.observedValue(), observedValue(&marker));
}
