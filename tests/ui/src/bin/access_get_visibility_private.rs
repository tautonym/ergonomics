mod owner {
    #[derive(ergonomics::Access)]
    pub struct Record {
        #[get(option_deref, vis = pub(self))]
        pub label: Option<String>,
    }
}
mod sibling {
    pub fn inspect(record: &super::owner::Record) {
        let _ = record.label();
    }
}
fn main() {}
