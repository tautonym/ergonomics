#![deny(unused_variables)]

struct Owner;

#[ergonomics::delegate(to = self)]
impl Owner {
    fn write(&self) {}

    #[delegate(method = write, args())]
    fn run(&self, value: u8);
}

fn main() {}
