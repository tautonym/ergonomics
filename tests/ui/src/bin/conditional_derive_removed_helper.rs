#[derive(ergonomics::Access)]
struct Config {
    #[get(copy)]
    value: u8,
    #[cfg_attr(any(), get(copy))]
    hidden: u8,
}

fn main() {
    let _ = Config {
        value: 1,
        hidden: 2,
    }
    .hidden();
}
