struct Value<'a>(&'a mut u8);
type Reply<'a> = core::result::Result<Value<'a>, ()>;
#[ergonomics::builder]
impl<'a> Value<'a> {
    #[builder]
    fn new(value: &'a mut u8) -> Reply<'a> {
        Ok(Self(value))
    }
}
fn main() {
    let mut value = 1;
    let pending = Value::builder().value(&mut value);
    let second = &mut value;
    let _ = pending.build();
    *second = 2;
}
