#[derive(ergonomics::Validate)]
#[validate(error = &'_ str, check(Self::check))]
struct Record(String);
impl Record {
    fn check(&self) -> Result<(), &str> {
        Err(&self.0)
    }
}

fn main() {
    let record = Record(String::from("borrowed"));
    let error = record.validate().unwrap_err();
    drop(record);
    println!("{error}");
}
