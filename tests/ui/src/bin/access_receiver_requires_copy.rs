#[derive(Clone, Copy, ergonomics::Access)]
struct Record<T> {
    #[get(copy, const_fn, receiver = self)]
    id: u8,
    payload: T,
}

fn main() {
    let owner = Record {
        id: 1,
        payload: String::from("not Copy"),
    };
    let _ = owner.id();
}
