#[derive(Clone, Copy, ergonomics::Access)]
struct Record<'a> {
    #[get(copy, const_fn, receiver = self)]
    value: &'a str,
}

fn main() {
    let retained;
    {
        let text = String::from("short lived");
        retained = Record { value: &text }.value();
    }
    println!("{retained}");
}
