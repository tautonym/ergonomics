struct Container;

#[ergonomics::builder]
impl Container {
    #[builder]
    fn new(values: Vec<&str>) -> Self {
        let _ = values;
        Self
    }
}

fn main() {}
