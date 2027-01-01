mod api {
    pub mod nested {
        #[derive(ergonomics::Access)]
        pub struct Record {
            #[get(option_ref)]
            #[into(vis = pub(in crate::api))]
            pub value: Option<u8>,
        }
    }
}
fn main() {
    let record = api::nested::Record { value: Some(7) };
    let _ = record.value();
    let _ = record.into_value();
}
