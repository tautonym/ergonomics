#[derive(ergonomics::Access)]
struct Config {
    #[get(copy)]
    count: u8,
    #[cfg(any())]
    #[get(copy)]
    secret: u8,
}

fn main() {
    let _ = Config { count: 1 }.secret();
}
