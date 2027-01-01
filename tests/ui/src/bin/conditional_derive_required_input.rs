#[derive(ergonomics::Builder)]
struct Config {
    #[cfg(all())]
    name: String,
    #[cfg(any())]
    removed: String,
}

fn main() {
    let _ = Config::builder().build();
}
