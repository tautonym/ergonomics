struct Case<T>(T);
#[ergonomics::builder]
impl<T> Case<T>
where
    T: for<'input> Fn(&'input str),
{
    #[builder]
    fn new<'input>(value: &'input str, callback: T) -> Self {
        callback(value);
        Self(callback)
    }
}
fn main() {}
