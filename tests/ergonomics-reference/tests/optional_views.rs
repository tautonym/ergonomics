#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::optional_views::{ClientOptions, ClientSummary, Limits, RequestPreview};

#[test]
fn omitted_options_remain_absent_in_public_views() {
    let options = ClientOptions::builder().build();
    assert_eq!(options.application_name(), None);
    assert_eq!(options.limits(), None);
    assert_eq!(
        options.preview(),
        RequestPreview {
            application_name: None,
            max_in_flight: None,
            has_credentials: false,
        }
    );
    assert_eq!(
        options.into_summary(),
        ClientSummary {
            application_name: None,
            max_in_flight: None,
        }
    );
}

#[test]
fn optional_builder_values_are_borrowed_without_reallocating() {
    let name = String::from("billing");
    let pointer = name.as_ptr();
    let options = ClientOptions::builder()
        .application_name(name)
        .limits(Limits { max_in_flight: 16 })
        .credential("CANARY-credential")
        .build();
    assert_eq!(options.application_name().unwrap().as_ptr(), pointer);
    assert_eq!(options.limits().unwrap().max_in_flight, 16);
    let preview = options.preview();
    assert_eq!(preview.application_name.unwrap().as_ptr(), pointer);
    assert_eq!(preview.max_in_flight, Some(16));
    assert!(preview.has_credentials);
    assert!(!format!("{options:#?}").contains("CANARY"));
    assert!(!format!("{preview:?}").contains("CANARY"));

    let summary = options.into_summary();
    assert_eq!(summary.application_name.as_ref().unwrap().as_ptr(), pointer);
    assert_eq!(summary.max_in_flight, Some(16));
}

#[test]
fn existing_optional_values_compose_with_builder_maybe_setters() {
    let options = ClientOptions::builder()
        .maybe_application_name(Some(String::from("worker")))
        .maybe_limits(None)
        .maybe_credential(None)
        .build();
    assert_eq!(options.application_name(), Some("worker"));
    assert_eq!(options.preview().max_in_flight, None);
    assert!(!options.preview().has_credentials);
}
