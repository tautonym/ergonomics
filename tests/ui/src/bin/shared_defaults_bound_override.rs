trait Allowed {}
struct Missing;
#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder, bound(T: Allowed))]
struct Settings<T> {
    #[builder(default)]
    marker: core::marker::PhantomData<T>,
}
fn main() {
    let _ = <Settings<Missing> as Default>::default();
}
