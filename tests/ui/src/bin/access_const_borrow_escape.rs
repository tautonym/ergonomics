#[derive(ergonomics::Access)]
struct Record {
    #[get(const_fn)]
    value: u8,
}

fn escape() -> &'static u8 {
    let owner = Record { value: 1 };
    owner.value()
}

fn main() {
    let _ = escape();
}
