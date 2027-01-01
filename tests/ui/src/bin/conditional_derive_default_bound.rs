struct Opaque;

#[derive(ergonomics::Default)]
struct Selected<T> {
    #[cfg(all())]
    value: T,
}

fn main() {
    let _ = Selected::<Opaque>::default();
}
