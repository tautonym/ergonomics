use ergonomics::{Builder, Display, Validated, Value};

fn lowercase(mut value: String) -> String {
    value.make_ascii_lowercase();
    value
}

fn nonempty(value: &str) -> Result<(), &'static str> {
    if value.is_empty() {
        Err("empty")
    } else {
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, Validated, Value, Display)]
#[validated(normalize(lowercase), validate(nonempty), error = &'static str, into)]
#[value(
    try_from = Self::new,
    from_str = Self::new,
    error = LabelRejection,
    as_ref(deref),
    into_inner,
)]
#[display(transparent)]
struct Label(String);

#[test]
fn explicit_value_adapters_share_the_generated_constructor() {
    let direct = Label::new("HELLO").unwrap();
    let converted = Label::try_from(String::from("HELLO")).unwrap();
    let parsed: Label = "HELLO".parse().unwrap();
    assert_eq!(direct, converted);
    assert_eq!(direct, parsed);
    assert_eq!(direct.as_ref(), "hello");
    assert_eq!(format!("{direct}"), "hello");
    assert_eq!(converted.into_inner(), "hello");
}

#[test]
fn value_adapter_rejections_keep_generated_recovery_contract() {
    let owned: LabelRejection = Label::try_from(String::new()).unwrap_err();
    let parsed: LabelRejection = "".parse::<Label>().unwrap_err();
    assert_eq!(owned.into_parts(), (String::new(), "empty"));
    assert_eq!(parsed.into_parts(), (String::new(), "empty"));
}

#[derive(Builder)]
struct Request {
    label: Label,
    #[builder(default = 3)]
    attempts: u8,
}

#[test]
fn record_builder_accepts_a_checked_value_without_changing_its_policy() {
    let request = Request::builder()
        .label(Label::new("WORKER").unwrap())
        .build();
    assert_eq!(request.label.as_ref(), "worker");
    assert_eq!(request.attempts, 3);
}

mod restricted {
    #[derive(ergonomics::Validated, ergonomics::Value)]
    #[validated(validate(nonzero), error = ())]
    #[value(into_inner)]
    pub(super) struct Small(u8);

    fn nonzero(value: &u8) -> Result<(), ()> {
        if *value == 0 {
            Err(())
        } else {
            Ok(())
        }
    }
}

#[test]
fn generated_methods_and_rejection_follow_owner_visibility() {
    let small = restricted::Small::new(4).unwrap();
    assert_eq!(small.into_inner(), 4);
    let rejection: restricted::SmallRejection = restricted::Small::new(0).err().unwrap();
    assert_eq!(rejection.into_parts(), (0, ()));
}
