struct NoClone;

#[derive(ergonomics::Access)]
struct Record {
    #[get(clone)]
    value: NoClone,
}

fn main() {}
