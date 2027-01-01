struct Failure;
struct Other;
impl From<Other> for Failure {
    fn from(_: Other) -> Self {
        Self
    }
}
#[derive(ergonomics::Validate)]
#[validate(error = Failure)]
struct Record(#[validate(check)] u8);
fn check(_: &u8) -> Result<(), Other> {
    Err(Other)
}

fn main() {}
