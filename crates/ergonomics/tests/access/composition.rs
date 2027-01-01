use super::MoveOnly;
use ergonomics::{Access, Builder, With};

#[derive(Access)]
struct RawNames {
    #[get]
    #[into]
    r#type: String,
    #[get(copy, name = r#match)]
    kind: u8,
    #[get(deref, name = body)]
    #[into(name = into_body)]
    payload: Vec<u8>,
}

#[test]
fn raw_identifiers_and_method_names_are_respected() {
    let record = RawNames {
        r#type: String::from("event"),
        kind: 3,
        payload: vec![1, 2],
    };
    assert_eq!(record.r#type(), "event");
    assert_eq!(record.r#match(), 3);
    assert_eq!(record.body(), [1, 2]);
    assert_eq!(record.into_body(), [1, 2]);

    let record = RawNames {
        r#type: String::from("control"),
        kind: 4,
        payload: Vec::new(),
    };
    assert_eq!(record.into_type(), "control");
}

mod public_api {
    #[derive(ergonomics::Access)]
    pub struct Record {
        #[get(deref)]
        topic: String,
        #[into]
        payload: Vec<u8>,
    }

    impl Record {
        pub fn new(topic: String, payload: Vec<u8>) -> Self {
            Self { topic, payload }
        }
    }
}

#[test]
fn selected_methods_on_a_public_type_are_public() {
    let record = public_api::Record::new(String::from("audit"), vec![1, 2]);
    assert_eq!(record.topic(), "audit");
    assert_eq!(record.into_payload(), [1, 2]);
}

#[derive(Access, Builder, With)]
struct BrokerRecord {
    #[builder(into)]
    #[get(deref)]
    topic: String,
    #[get(deref)]
    #[into]
    payload: Vec<u8>,
    #[builder(default = 0)]
    #[get(copy)]
    #[with]
    partition: u32,
}

#[test]
fn access_builder_and_with_combine_on_an_ordinary_declaration() {
    let record = BrokerRecord::builder()
        .topic("audit.events")
        .payload(vec![1, 2, 3])
        .build()
        .with_partition(4);
    assert_eq!(record.topic(), "audit.events");
    assert_eq!(record.partition(), 4);
    assert_eq!(record.payload(), [1, 2, 3]);
    assert_eq!(record.into_payload(), [1, 2, 3]);
}

#[derive(Access)]
struct Empty {}

#[derive(Access)]
struct Unselected {
    value: MoveOnly,
}

#[test]
fn empty_and_unselected_declarations_remain_ordinary_structs() {
    let _empty = Empty {};
    let record = Unselected { value: MoveOnly(9) };
    assert_eq!(record.value.0, 9);
}
