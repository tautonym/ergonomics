mod operations {
    #[ergonomics::extension(PrivateExt)]
    impl String {
        fn observed(&self) -> usize {
            self.len()
        }
    }
}

use operations::PrivateExt;

fn main() {}
