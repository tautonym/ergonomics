struct NoDeref;
#[derive(ergonomics::Access)]
struct Record<T> {
    #[get(option_deref)]
    value: Option<T>,
}
fn main() {
    let record = Record {
        value: Some(NoDeref),
    };
    let _ = record.value();
}
