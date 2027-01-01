#[derive(ergonomics::EnumCode, ergonomics::Variants, ergonomics::Default)]
pub enum Delivery {
    #[code("queued", alias = "pending")]
    #[variant(is, try_into)]
    #[default]
    Queued,
    #[code("sent")]
    #[variant(is)]
    Sent,
}

#[test]
fn enum_inspection_and_explicit_default_compose_with_codes() {
    let value = Delivery::default();
    assert!(value.is_queued());
    assert_eq!(value.as_str(), "queued");
    assert!(value.try_into_queued().is_ok());
    let sent = Delivery::parse_code("sent").unwrap();
    assert!(sent.is_sent());
    assert_eq!(sent.try_into_queued().err().unwrap().as_str(), "sent");
    assert_eq!(Delivery::CODES, ["queued", "sent"]);
}

#[derive(ergonomics::EnumCode, ergonomics::Display)]
pub enum HumanMessage {
    #[code("ready", alias = "r")]
    #[display("Ready to receive messages")]
    Ready,
    #[code("stopped")]
    #[display("The consumer has stopped")]
    Stopped,
}

#[test]
fn unselected_display_can_use_a_separate_human_message_policy() {
    let value = HumanMessage::parse_code("r").unwrap();
    assert_eq!(value.as_str(), "ready");
    assert_eq!(value.to_string(), "Ready to receive messages");
    assert_eq!(HumanMessage::Stopped.as_str(), "stopped");
    assert_eq!(HumanMessage::CODES, ["ready", "stopped"]);
}

#[derive(ergonomics::Builder, ergonomics::Patch)]
pub struct Settings {
    #[builder(default = Delivery::Queued)]
    #[patch]
    delivery: Delivery,
}

#[test]
fn codes_can_enter_existing_builders_and_patches_as_typed_values() {
    let settings = Settings::builder().build();
    assert_eq!(settings.delivery.as_str(), "queued");
    let delivery = Delivery::parse_code("sent").unwrap();
    let settings = SettingsPatch::new().delivery(delivery).apply(settings);
    assert_eq!(settings.delivery.as_str(), "sent");
}

mod visibility {
    #[derive(ergonomics::EnumCode)]
    #[code(display, from_str)]
    pub(super) enum Restricted {
        #[code("inside", alias = "local")]
        Inside,
    }
}

#[test]
fn methods_catalog_and_error_follow_the_owner_visibility() {
    use visibility::{Restricted, RestrictedParseError};
    assert_eq!(Restricted::Inside.as_str(), "inside");
    assert_eq!(
        Restricted::parse_code("local").unwrap().to_string(),
        "inside"
    );
    assert_eq!(Restricted::CODES, ["inside"]);
    let error: RestrictedParseError = match "outside".parse::<Restricted>() {
        Err(error) => error,
        Ok(_) => panic!("unexpected code"),
    };
    assert_eq!(error.to_string(), "unknown code for Restricted");
}
