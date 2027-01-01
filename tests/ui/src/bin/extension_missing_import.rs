mod operations {
    #[ergonomics::extension(pub StringExt)]
    impl String {
        fn byte_count(&self) -> usize {
            self.len()
        }
    }
}

fn main() {
    let _ = String::from("missing import").byte_count();
}
