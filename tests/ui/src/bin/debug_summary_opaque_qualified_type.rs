macro_rules! inspector {
    () => {
        Inspector
    };
}
struct Inspector;
trait Inspect {
    fn inspect(value: &u8) -> u8;
}
impl Inspect for Inspector {
    fn inspect(value: &u8) -> u8 {
        *value
    }
}
#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = <inspector!() as Inspect>::inspect)]
    value: u8,
}
fn main() {}
