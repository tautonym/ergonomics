struct Opaque;

#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Selected<T> {
    #[cfg(all())]
    #[debug(show)]
    value: T,
}

fn main() {
    let _ = format!("{:?}", Selected { value: Opaque });
}
