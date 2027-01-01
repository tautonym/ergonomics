mod hidden {
    pub struct Service;
    #[ergonomics::builder]
    impl Service {
        #[builder]
        fn run(&self) {}
    }
}
fn main() {
    hidden::Service.run_builder().call();
}
