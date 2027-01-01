mod hidden {
    #[derive(ergonomics::Access)]
    struct Record {
        #[get(copy)]
        value: u8,
    }

    pub fn make() -> Record {
        Record { value: 1 }
    }
}

fn main() {
    let _ = hidden::make().value();
}
