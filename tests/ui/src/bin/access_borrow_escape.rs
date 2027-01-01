#[derive(ergonomics::Access)]
struct Record {
    #[get(deref)]
    text: String,
}

fn main() {
    let view;
    {
        let record = Record {
            text: String::from("temporary"),
        };
        view = record.text();
    }
    println!("{view}");
}
