use ergonomics_reference::optional_views::{ClientOptions, Limits};

fn main() {
    let options = ClientOptions::builder()
        .application_name("billing")
        .limits(Limits { max_in_flight: 16 })
        .credential("example-token")
        .build();

    let preview = options.preview();
    assert_eq!(preview.application_name, Some("billing"));
    assert!(preview.has_credentials);
    println!("{preview:?}");

    let summary = options.into_summary();
    assert_eq!(summary.application_name.as_deref(), Some("billing"));
    println!("{summary:?}");
}
