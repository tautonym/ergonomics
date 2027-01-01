struct Owner;

#[ergonomics::delegate(to = self)]
impl Owner {
    #[delegate(method = run, args())]
    fn r#run(&self);
}

fn main() {}
