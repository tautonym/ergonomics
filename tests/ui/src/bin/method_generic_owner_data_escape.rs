struct Borrowed<'data, T: ?Sized>(&'data T);

#[ergonomics::method]
fn value<'data, T: ?Sized>(owner: &Borrowed<'data, T>) -> &'data T {
    owner.0
}

fn main() {
    let escaped;
    {
        let data = String::from("local");
        escaped = Borrowed(data.as_str()).value();
    }
    println!("{escaped}");
}
