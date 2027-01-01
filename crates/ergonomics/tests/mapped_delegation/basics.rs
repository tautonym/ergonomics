use std::cell::RefCell;

#[derive(Debug, PartialEq)]
enum Method {
    Get,
    Post,
}

#[derive(Default)]
struct Client {
    calls: RefCell<Vec<(Method, String)>>,
}

#[ergonomics::delegate(to = self)]
impl Client {
    fn request(&self, method: Method, path: &str) -> usize {
        self.calls.borrow_mut().push((method, path.to_owned()));
        self.calls.borrow().len()
    }

    fn count(&self) -> usize {
        self.calls.borrow().len()
    }

    #[delegate(method = request, args(Method::Get, path))]
    fn get(&self, path: &str) -> usize;

    #[delegate(method = request, args(Method::Post, &path))]
    fn post_owned(&self, path: String) -> usize;

    #[delegate(method = request, args(Method::Get, "/health"))]
    fn health(&self) -> usize;

    #[delegate(method = count, args())]
    fn probe(&self, _unused: u8) -> usize;
}

#[test]
fn constants_borrowing_and_empty_lists_select_the_authored_operation() {
    let client = Client::default();
    assert_eq!(client.get("/events"), 1);
    assert_eq!(client.post_owned("/jobs".to_owned()), 2);
    assert_eq!(client.health(), 3);
    assert_eq!(client.probe(9), 3);
    assert_eq!(
        *client.calls.borrow(),
        [
            (Method::Get, "/events".to_owned()),
            (Method::Post, "/jobs".to_owned()),
            (Method::Get, "/health".to_owned()),
        ]
    );
}

struct Queue(Vec<usize>);

#[ergonomics::delegate(to = self)]
impl Queue {
    fn push(&mut self, value: usize) {
        self.0.push(value);
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    #[delegate(method = push, args(self.len()))]
    fn append_length(&mut self);
}

#[test]
fn direct_call_preserves_two_phase_mutable_receiver_borrowing() {
    let mut queue = Queue(vec![7]);
    queue.append_length();
    assert_eq!(queue.0, [7, 1]);
}

struct Component;
impl Component {
    fn pair<T, const N: usize>(&self, seed: T, values: [T; N]) -> (T, [T; N]) {
        (seed, values)
    }

    fn view<'a>(&self, value: &'a str) -> &'a str {
        value
    }

    fn rewrite(&self, value: String) -> String {
        value
    }
}

struct Adapter(Component);

#[ergonomics::delegate(to = 0)]
impl Adapter {
    #[delegate(method = pair, args(seed, values))]
    fn reorder<T, const N: usize>(&self, values: [T; N], seed: T) -> (T, [T; N]);

    #[delegate(method = view, args(second))]
    fn second<'a>(&self, _first: &'a str, second: &'a str) -> &'a str;

    #[delegate(args({ value.push('!'); value }))]
    fn rewrite(&self, mut value: String) -> String;
}

#[test]
fn mapped_calls_preserve_generics_argument_lifetimes_and_mutable_inputs() {
    let adapter = Adapter(Component);
    let (seed, values) = adapter.reorder([String::from("a")], String::from("b"));
    assert_eq!(seed, "b");
    assert_eq!(values, ["a"]);
    let second = String::from("second");
    assert_eq!(adapter.second("first", &second).as_ptr(), second.as_ptr());
    assert_eq!(adapter.rewrite(String::from("hello")), "hello!");
}

trait Encode {
    fn boolean(&mut self, value: bool);
}
struct Encoder(Vec<u8>);
impl Encoder {
    fn byte(&mut self, value: u8) {
        self.0.push(value);
    }
}
#[ergonomics::delegate(to = self)]
impl Encode for Encoder {
    #[delegate(method = byte, args(value as u8))]
    fn boolean(&mut self, value: bool);
}

#[test]
fn selected_trait_mapping_uses_the_authored_inherent_target() {
    let mut encoder = Encoder(Vec::new());
    Encode::boolean(&mut encoder, true);
    assert_eq!(encoder.0, [1]);
}

struct Counter(usize);
#[ergonomics::delegate(to = self)]
impl Counter {
    const fn add(&self, value: usize) -> usize {
        self.0 + value
    }

    #[delegate(method = add, args(1))]
    const fn next(&self) -> usize;
}

#[test]
fn const_mapping_retains_native_const_evaluation() {
    const VALUE: usize = Counter(4).next();
    assert_eq!(VALUE, 5);
}
