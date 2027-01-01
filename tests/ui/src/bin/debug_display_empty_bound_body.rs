#[derive(ergonomics::Debug)]
#[debug(display, bound())]
struct Value<T>(T);
impl<T: core::fmt::Display> core::fmt::Display for Value<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}
fn main() {}
