struct Owner<T>(T);

#[ergonomics::method]
fn values<T>(_owner: Owner<T>) -> impl Iterator<Item = u8> {
    [7].into_iter()
}

fn main() {
    let values = {
        let data = String::from("captured through T");
        Owner(data.as_str()).values()
    };
    let _ = values.count();
}
