use super::{events, record, reset_events, NoDefault};

fn option_value(name: &'static str, value: usize) -> usize {
    record("default", name);
    value
}

#[derive(ergonomics::Default)]
struct RequestOptions {
    #[default(option_value("frame", 1024))]
    frame: usize,
    #[default(option_value("buffered", 4096))]
    buffered: usize,
}

struct Endpoint(&'static str);

impl From<Endpoint> for String {
    fn from(value: Endpoint) -> Self {
        record("convert", value.0);
        value.0.to_owned()
    }
}

#[derive(ergonomics::Builder)]
struct Request {
    #[builder(into)]
    endpoint: String,
    #[builder(default)]
    options: RequestOptions,
}

#[test]
fn a_nested_default_policy_runs_at_build_after_setter_conversions() {
    reset_events();
    let builder = Request::builder().endpoint(Endpoint("broker"));
    assert_eq!(events(), [("convert", "broker")]);
    let request = builder.build();
    assert_eq!(request.endpoint, "broker");
    assert_eq!(request.options.frame, 1024);
    assert_eq!(request.options.buffered, 4096);
    assert_eq!(
        events(),
        [
            ("convert", "broker"),
            ("default", "frame"),
            ("default", "buffered"),
        ]
    );
}

#[test]
fn supplied_nested_options_suppress_their_entire_default_policy() {
    reset_events();
    let request = Request::builder()
        .endpoint("broker")
        .options(RequestOptions {
            frame: 4,
            buffered: 8,
        })
        .build();
    assert!(events().is_empty());
    assert_eq!(request.options.frame, 4);
    assert_eq!(request.options.buffered, 8);
}

#[derive(ergonomics::Default)]
struct GenericOptions<T> {
    value: T,
}

#[derive(ergonomics::Builder)]
struct GenericRequest<T> {
    #[builder(default)]
    options: GenericOptions<T>,
}

#[test]
fn supplied_generic_options_need_no_default_implementation() {
    let request = GenericRequest::builder()
        .options(GenericOptions {
            value: NoDefault(19),
        })
        .build();
    assert_eq!(request.options.value.0, 19);
}

#[test]
fn abandoning_a_builder_does_not_evaluate_nested_defaults() {
    reset_events();
    let builder = Request::builder().endpoint("broker");
    drop(builder);
    assert!(events().is_empty());
}

#[derive(ergonomics::Default, ergonomics::Builder)]
struct SeparatePolicies {
    #[default(3)]
    #[builder(default)]
    attempts: u8,
}

#[test]
fn field_default_and_builder_default_are_independent_explicit_policies() {
    assert_eq!(SeparatePolicies::default().attempts, 3);
    assert_eq!(SeparatePolicies::builder().build().attempts, 0);
    assert_eq!(SeparatePolicies::builder().attempts(7).build().attempts, 7);
}

struct CheckedRequest {
    endpoint: String,
    options: RequestOptions,
}

#[ergonomics::builder]
impl CheckedRequest {
    #[builder]
    fn new(
        #[builder(into)] endpoint: String,
        #[builder(default)] options: RequestOptions,
    ) -> Result<Self, &'static str> {
        record("constructor", "checked");
        if options.frame == 0 || options.buffered < options.frame {
            return Err("invalid limits");
        }
        Ok(Self { endpoint, options })
    }
}

#[test]
fn a_constructor_builder_receives_defaults_once_and_still_validates_supplied_options() {
    reset_events();
    let request = CheckedRequest::builder()
        .endpoint("broker")
        .build()
        .unwrap();
    assert_eq!(request.endpoint, "broker");
    assert_eq!(request.options.frame, 1024);
    assert_eq!(
        events(),
        [
            ("default", "frame"),
            ("default", "buffered"),
            ("constructor", "checked"),
        ]
    );
    reset_events();
    let result = CheckedRequest::builder()
        .endpoint("broker")
        .options(RequestOptions {
            frame: 8,
            buffered: 4,
        })
        .build();
    assert!(matches!(result, Err("invalid limits")));
    assert_eq!(events(), [("constructor", "checked")]);
}
