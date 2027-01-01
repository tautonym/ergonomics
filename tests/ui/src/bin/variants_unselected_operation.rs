#[derive(ergonomics::Variants)]
enum Event {
    #[variant(as_ref)]
    Data(String),
}

fn main() {
    let _ = Event::Data(String::from("borrow only")).try_into_data();
}
