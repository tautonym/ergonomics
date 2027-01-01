mod hidden {
    #[derive(ergonomics::Variants)]
    enum Event {
        #[variant(is)]
        Data(u8),
    }

    pub fn make() -> Event {
        Event::Data(1)
    }
}

fn main() {
    let _ = hidden::make().is_data();
}
