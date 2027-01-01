mod first {
    #[ergonomics::extension(pub FirstExt)]
    impl String {
        fn observed(&self) -> usize {
            self.len()
        }
    }
}

mod second {
    #[ergonomics::extension(pub SecondExt)]
    impl String {
        fn observed(&self) -> usize {
            self.len()
        }
    }
}

use first::FirstExt;
use second::SecondExt;

fn main() {
    let _ = String::from("ambiguous").observed();
}
