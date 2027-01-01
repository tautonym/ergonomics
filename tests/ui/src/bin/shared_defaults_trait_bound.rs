struct Missing;
#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings<T> {
    #[builder(default)]
    value: T,
}
fn main() {
    let _ = <Settings<Missing> as Default>::default();
}
