use ergonomics_reference::optional_views::ClientOptions;
fn main() {
    let options = ClientOptions::builder().credential("private").build();
    let _ = options.credential();
}
