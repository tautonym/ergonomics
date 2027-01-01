pub trait Family<'a> {
    type Value;
}
impl Family<'_> for () {
    type Value = ();
}

#[ergonomics::extension(pub FamilyExt)]
impl u8 {
    fn family(&self) -> impl for<'a> Family<'a, Value = impl Copy> {
        ()
    }
}

fn main() {}
