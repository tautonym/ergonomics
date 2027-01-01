struct Opaque;
#[derive(ergonomics::Validated)]
#[validated(validate(check), error = Opaque)]
struct Checked(u8);
fn check(_: &u8) -> Result<(), Opaque> {
    Err(Opaque)
}
fn main() {
    let error = Checked::new(0).err().unwrap();
    println!("{error:?}");
}
