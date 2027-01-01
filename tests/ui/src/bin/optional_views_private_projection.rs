use ergonomics_reference::optional_views::ClientOptions;
fn main() {
    let options = ClientOptions::builder().application_name("billing").build();
    let _ = options.application_name();
    let _ = options.into_application_name();
}
