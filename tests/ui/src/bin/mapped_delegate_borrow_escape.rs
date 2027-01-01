struct Owner;

#[ergonomics::delegate(to = self)]
impl Owner {
    fn view<'a>(&self, value: &'a str) -> &'a str {
        value
    }

    #[delegate(method = view, args(String::from("temporary").as_str()))]
    fn run(&self) -> &str;
}

fn main() {}
