#[derive(ergonomics::Builder)]
struct Input {
    value: u8,
}

trait Preview {
    fn build(self) -> &'static str;
}

impl<State> Preview for InputBuilder<State> {
    fn build(self) -> &'static str {
        "preview"
    }
}

fn main() {
    let _ = Input::builder().build();
}
