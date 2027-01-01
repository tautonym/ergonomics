#[derive(ergonomics::Clone)]
struct Exclusive<'a>(&'a mut u8);

fn main() {
    let mut value = 1;
    let view = Exclusive(&mut value);
    let _ = Clone::clone(&view);
}
