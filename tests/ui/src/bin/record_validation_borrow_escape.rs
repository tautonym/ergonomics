#[derive(ergonomics::Validate)]
#[validate(error = &'_ str, check(Self::check))]
struct Record(String);
impl Record {
    fn check(&self) -> Result<(), &str> {
        Err(&self.0)
    }
}

fn escape() -> &'static str {
    let record = Record(String::from("borrowed"));
    record.validate().unwrap_err()
}

fn main() {}
