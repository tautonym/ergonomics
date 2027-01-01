struct Opaque;

#[derive(ergonomics::Clone)]
struct Selected<T> {
    #[cfg(all())]
    value: T,
    #[cfg(any())]
    removed: u8,
}

fn main() {
    let value = Selected { value: Opaque };
    let _ = value.clone();
}
