struct NoClone;

#[derive(ergonomics::Clone)]
struct Wrapper<T>(T);

fn main() {
    let value = Wrapper(NoClone);
    let _ = Clone::clone(&value);
}
