struct View<'input>(&'input str);

#[ergonomics::builder]
impl<'input> View<'input> {
    #[builder]
    fn new(
        value: impl Into<&'input str>,
        select: impl for<'item> Fn(&'item str) -> &'item str,
    ) -> Self {
        Self(select(value.into()))
    }
}

#[test]
fn borrowed_owner_and_higher_ranked_callback_keep_the_original_borrow() {
    let text = String::from("events");
    let view = View::builder()
        .select(|value| &value[1..])
        .value(text.as_str())
        .build();
    assert!(std::ptr::eq(view.0, &text[1..]));
}

struct Size(usize);

// Exercise impl-level input lifetimes without adding a lifetime to the owner.
#[allow(clippy::extra_unused_lifetimes)]
#[ergonomics::builder]
impl<'input> Size {
    #[builder]
    fn new(source: impl AsRef<str> + 'input) -> Self {
        Self(source.as_ref().len())
    }
}

#[test]
fn input_only_lifetime_does_not_retain_an_owned_result() {
    let result = {
        let text = String::from("owned result");
        Size::builder().source(text.as_str()).build()
    };
    assert_eq!(result.0, 12);
}

struct Checked<'input>(&'input str);

#[ergonomics::builder]
impl<'input> Checked<'input> {
    #[builder]
    fn new(source: impl Into<&'input str>) -> Result<Self, &'input str> {
        let value = source.into();
        if value == "reject" {
            Err(value)
        } else {
            Ok(Self(value))
        }
    }
}

#[test]
fn borrowed_success_and_error_retain_the_declared_relationship() {
    let text = String::from("accept");
    let checked = Checked::builder().source(text.as_str()).build().unwrap();
    assert!(std::ptr::eq(checked.0, text.as_str()));
    let rejected = String::from("reject");
    let error = Checked::builder()
        .source(rejected.as_str())
        .build()
        .err()
        .unwrap();
    assert!(std::ptr::eq(error, rejected.as_str()));
}
