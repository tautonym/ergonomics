#[derive(ergonomics::Clone, ergonomics::Copy)]
struct View<'a>(&'a str);

fn main() {
    let escaped = {
        let text = String::from("temporary");
        let view = View(text.as_str());
        let duplicate = view;
        println!("{}", view.0);
        duplicate
    };
    println!("{}", escaped.0);
}
