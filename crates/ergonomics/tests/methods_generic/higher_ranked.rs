trait Read<'a> {
    fn read(&'a self) -> &'a str;
}

trait Encode<U> {
    fn encode(&self, input: U) -> String;
}

struct Codec(String);

impl<'a> Read<'a> for Codec {
    fn read(&'a self) -> &'a str {
        &self.0
    }
}

impl Encode<u8> for Codec {
    fn encode(&self, input: u8) -> String {
        format!("{}:{input}", self.0)
    }
}

struct Reader<T>
where
    for<'a> T: Read<'a>,
{
    inner: T,
}

#[ergonomics::method]
fn text<T>(reader: &Reader<T>) -> &str
where
    for<'a> T: Read<'a>,
{
    reader.inner.read()
}

#[ergonomics::method]
fn encoded<T, U>(reader: &Reader<T>, input: U) -> String
where
    T: for<'a> Read<'a> + Encode<U>,
{
    reader.inner.encode(input)
}

#[test]
fn owner_only_predicate_keeps_its_higher_ranked_binder_intact() {
    let reader = Reader {
        inner: Codec(String::from("read")),
    };
    let method = reader.text();
    assert_eq!(method, "read");
    assert!(std::ptr::eq(method, text(&reader)));
}

#[test]
fn trait_level_binder_stays_attached_when_cross_bounds_are_split() {
    let reader = Reader {
        inner: Codec(String::from("encode")),
    };
    assert_eq!(reader.encoded::<u8>(7), "encode:7");
    assert_eq!(reader.encoded::<u8>(9), encoded(&reader, 9_u8));
}

trait Format<'a, U> {
    fn format(&'a self, input: U) -> String;
}

impl<'a> Format<'a, u8> for Codec {
    fn format(&'a self, input: u8) -> String {
        format!("{}:{input}", self.0)
    }
}

impl<'a, 'b> Format<'a, &'b str> for Codec {
    fn format(&'a self, input: &'b str) -> String {
        format!("{}:{input}", self.0)
    }
}

struct Holder<T>(T);

#[ergonomics::method]
fn formatted<T, U>(holder: &Holder<T>, input: U) -> String
where
    for<'a> T: Format<'a, U>,
{
    holder.0.format(input)
}

#[test]
fn method_dependent_higher_ranked_predicate_stays_on_the_method() {
    let holder = Holder(Codec(String::from("value")));
    assert_eq!(holder.formatted::<u8>(3), "value:3");
    assert_eq!(holder.formatted::<&str>("str"), "value:str");
    assert_eq!(formatted(&holder, 4_u8), "value:4");
}
