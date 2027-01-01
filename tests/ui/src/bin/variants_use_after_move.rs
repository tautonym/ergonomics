#[derive(ergonomics::Variants)]
enum Event {
    #[variant(try_into)]
    Data(String),
    #[variant(is)]
    Closed,
}

fn main() {
    let event = Event::Data(String::from("owned"));
    let _result = event.try_into_data();
    let _ = event.is_closed();
}
