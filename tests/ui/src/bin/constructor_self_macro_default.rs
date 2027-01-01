macro_rules! configured {
    ($value:expr) => {
        $value
    };
}

struct Container<T> {
    value: T,
    limit: usize,
}

#[ergonomics::builder]
impl<T> Container<T> {
    const LIMIT: usize = 4;

    #[builder]
    fn new(value: T, #[builder(default = configured!(Self::LIMIT))] limit: usize) -> Self {
        Self { value, limit }
    }
}

fn main() {}
