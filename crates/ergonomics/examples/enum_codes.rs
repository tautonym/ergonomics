//! Keep protocol codes explicit while accepting selected legacy spellings.

#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
pub enum Acknowledgment {
    #[code("leader", alias = "1", alias = "primary")]
    Leader,
    #[code("all", alias = "-1")]
    All,
    #[code("none", alias = "0")]
    None,
}

#[derive(ergonomics::Builder)]
struct PublishOptions {
    #[builder(default = Acknowledgment::All)]
    acknowledgment: Acknowledgment,
}

fn main() -> Result<(), AcknowledgmentParseError> {
    let options = PublishOptions::builder()
        .acknowledgment("primary".parse()?)
        .build();
    assert_eq!(options.acknowledgment.as_str(), "leader");
    println!("canonical acknowledgment: {}", options.acknowledgment);

    let defaults = PublishOptions::builder().build();
    assert_eq!(defaults.acknowledgment.as_str(), "all");
    assert_eq!(Acknowledgment::CODES, ["leader", "all", "none"]);

    let supplied = "ALL ";
    let unknown = Acknowledgment::parse_code(supplied).ok_or(supplied);
    assert_eq!(unknown.err(), Some("ALL "));
    println!("accepted canonical codes: {:?}", Acknowledgment::CODES);
    Ok(())
}
