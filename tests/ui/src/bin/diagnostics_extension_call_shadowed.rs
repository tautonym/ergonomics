#[ergonomics::builder]
fn invoke(value: u8) -> u8 {
    value
}

trait Preview {
    fn call(self) -> &'static str;
}

impl<State> Preview for InvokeBuilder<State> {
    fn call(self) -> &'static str {
        "preview"
    }
}

fn main() {
    let _ = invoke_builder().call();
}
