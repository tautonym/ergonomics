struct Owner<T>(T);

#[ergonomics::method]
fn label<'call, T>(_owner: &Owner<T>, value: &'call str) -> &'call str {
    value
}

fn main() {
    let owner = Owner(1_u8);
    let escaped;
    {
        let label = String::from("local");
        escaped = owner.label(&label);
    }
    println!("{escaped}");
}
