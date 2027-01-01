#[derive(ergonomics::Variants)]
enum Event {
    #[variant(as_ref)]
    Data(String),
}

fn main() {
    let borrowed = {
        let event = Event::Data(String::from("local"));
        event.as_data().expect("data")
    };
    println!("{borrowed}");
}
