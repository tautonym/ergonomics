struct Borrowed<'data>(&'data str);

#[ergonomics::method]
async fn into_value<'data>(owner: Borrowed<'data>) -> &'data str {
    owner.0
}

fn require_static<T: 'static>(_value: T) {}

fn main() {
    let data = String::from("local");
    require_static(Borrowed(&data).into_value());
}
