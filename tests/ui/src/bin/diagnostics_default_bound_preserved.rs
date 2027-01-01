struct NoDefault;

#[derive(ergonomics::Builder)]
struct Defaults<T> {
    required: u8,
    #[builder(default)]
    fallback: T,
}

fn main() {
    let _ = Defaults::<NoDefault>::builder().required(3).build();
}
