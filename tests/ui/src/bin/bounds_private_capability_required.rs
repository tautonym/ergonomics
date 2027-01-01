trait CloneCapability: Clone {}
impl CloneCapability for String {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: CloneCapability))]
struct Record<T>(T);

fn require_clone<T: Clone>() {}

fn main() {
    require_clone::<Record<u16>>();
}
