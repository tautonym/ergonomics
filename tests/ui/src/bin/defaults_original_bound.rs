trait Allowed {}
#[derive(ergonomics::Default)]
#[default(bound())]
struct Value<T: Allowed>(core::marker::PhantomData<T>);
struct Denied;
fn main() {
    let _ = Value::<Denied>::default();
}
