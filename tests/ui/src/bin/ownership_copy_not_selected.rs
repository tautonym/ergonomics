#[derive(ergonomics::Clone)]
struct CloneOnly(u8);

fn require_copy<T: Copy>(_: T) {}

fn main() {
    require_copy(CloneOnly(1));
}
