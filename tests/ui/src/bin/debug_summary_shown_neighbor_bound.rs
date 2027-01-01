struct Opaque;
#[derive(ergonomics::Debug)]
struct Config<T> {
    #[debug(summary = String::len)]
    label: String,
    shown: T,
}
fn main() {
    let _ = format!(
        "{:?}",
        Config {
            label: String::new(),
            shown: Opaque
        }
    );
}
