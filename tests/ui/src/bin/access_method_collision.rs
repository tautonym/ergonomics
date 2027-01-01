#[derive(ergonomics::Access)]
struct Record {
    #[into]
    payload: Vec<u8>,
    #[get]
    into_payload: u8,
}

fn main() {}
