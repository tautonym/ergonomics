#[derive(ergonomics::Access)]
#[repr(packed)]
struct Record {
    #[get]
    value: u32,
}

fn main() {}
