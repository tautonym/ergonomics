#[derive(ergonomics::Clone)]
struct Record {
    id: u64,
}

fn main() {
    let original = Record { id: 7 };
    let generated = original.clone();
    assert_eq!(original.id, generated.id);

    let authored = generated.id.clone();
    assert_eq!(authored, 7);
}
