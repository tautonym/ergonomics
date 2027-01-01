#[ergonomics::builder]
fn r#match(r#type: String) -> String {
    r#type
}

fn main() {
    let _ = match_builder().call();
}
