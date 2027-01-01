mod owner {
    #[derive(ergonomics::Access)]
    pub struct Record {
        #[get(option_deref, vis = pub)]
        #[into(vis = pub(self))]
        pub label: Option<String>,
    }
}
mod sibling {
    pub fn consume(record: super::owner::Record) {
        let _ = record.label();
        let _ = record.into_label();
    }
}
fn main() {}
