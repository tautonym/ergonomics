mod outer {
    pub mod inner {
        #[derive(ergonomics::Patch)]
        #[patch(lookup(error = u8))]
        pub(super) struct Config {
            #[patch(key = "VALUE", parse = parse)]
            value: u8,
        }
        fn parse(_: &'static str, _: &str) -> Result<u8, u8> {
            Ok(1)
        }
    }
}
fn main() {
    let _ = outer::inner::ConfigPatch::try_from_lookup(|_| Ok(Some("1")));
}
