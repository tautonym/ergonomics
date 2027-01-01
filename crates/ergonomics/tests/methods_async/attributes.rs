use super::support::{finish, SuspendOnce};

struct Marker;

#[ergonomics::method(name = r#type)]
#[doc = "Observe a value after a real suspension."]
#[must_use = "read the observed value"]
#[inline]
async fn value(_marker: &Marker, value: u8) -> u8 {
    SuspendOnce::new().await;
    value
}

#[ergonomics::method]
#[deprecated(note = "use value instead")]
async fn legacy(marker: &Marker) -> u8 {
    value(marker, 11).await
}

#[ergonomics::method]
#[allow(non_snake_case)]
#[cold]
async fn observedValue(_marker: &Marker) -> u8 {
    SuspendOnce::new().await;
    13
}

#[test]
#[allow(deprecated)]
fn reviewed_attributes_aliases_and_module_dispatch_keep_both_routes_usable() {
    let marker = Marker;
    assert_eq!(finish(marker.r#type(7)), finish(value(&marker, 7)));
    assert_eq!(finish(marker.legacy()), finish(legacy(&marker)));
    assert_eq!(
        finish(marker.observedValue()),
        finish(observedValue(&marker))
    );
}

#[test]
fn renamed_method_is_available_through_ordinary_ufcs() {
    assert_eq!(finish(Marker::r#type(&Marker, 17)), 17);
}
