use super::support::Converted;
use std::cell::Cell;
use std::rc::Rc;

struct Container;

#[ergonomics::builder]
impl Container {
    #[builder]
    fn new(value: impl AsRef<str>) -> Self {
        let _ = value;
        Self
    }
}

#[test]
fn formerly_rejected_constructor_declaration_is_supported() {
    let _: Container = Container::builder().value("events").build();
    let _: Container = Container::new(String::from("direct"));
}

#[derive(Debug, PartialEq, Eq)]
struct Record {
    name: String,
    title: String,
    attempts: u8,
    tag: Option<String>,
}

#[ergonomics::builder]
impl Record {
    #[builder]
    fn new(
        name: impl AsRef<str>,
        title: impl Into<String>,
        #[builder(default = 3)] attempts: u8,
        #[builder(into)] tag: Option<String>,
    ) -> Self {
        Self {
            name: name.as_ref().to_owned(),
            title: title.into(),
            attempts,
            tag,
        }
    }
}

#[test]
fn anonymous_types_and_setter_order_preserve_the_positional_contract() {
    let direct = Record::new("name", String::from("title"), 9, Some("tag".into()));
    let named = Record::builder()
        .title(String::from("title"))
        .tag("tag")
        .attempts(9)
        .name("name")
        .build();
    assert_eq!(named, direct);
}

#[test]
fn concrete_defaults_and_optional_setters_keep_their_policy() {
    let default = Record::builder().name("name").title("title").build();
    assert_eq!(default.attempts, 3);
    assert_eq!(default.tag, None);
    let explicit = Record::builder()
        .maybe_tag(None)
        .name(String::from("name"))
        .title("title")
        .attempts(0)
        .build();
    assert_eq!(explicit.attempts, 0);
    assert_eq!(explicit.tag, None);
}

struct Required(String);

#[ergonomics::builder]
impl Required {
    #[builder]
    fn new(#[builder(required)] value: impl Into<String>) -> Self {
        Self(value.into())
    }
}

#[test]
fn conversion_is_deferred_until_the_constructor_uses_the_value() {
    let conversions = Rc::new(Cell::new(0));
    let value = String::from("owned");
    let pointer = value.as_ptr();
    let builder = Required::builder().value(Converted {
        conversions: conversions.clone(),
        value,
    });
    assert_eq!(conversions.get(), 0);
    let result = builder.build();
    assert_eq!(conversions.get(), 1);
    assert_eq!(result.0.as_ptr(), pointer);
}

#[test]
fn dropping_an_unfinished_builder_does_not_run_into() {
    let conversions = Rc::new(Cell::new(0));
    drop(Required::builder().value(Converted {
        conversions: conversions.clone(),
        value: "unused".into(),
    }));
    assert_eq!(conversions.get(), 0);
}
