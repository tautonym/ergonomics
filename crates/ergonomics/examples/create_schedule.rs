//! A plain application command with generated construction and selected updates.
//!
//! This example builds input data. Domain rules such as validating an IANA time
//! zone belong in the application's checked constructor or command handler.

#[derive(ergonomics::Builder, ergonomics::With)]
struct CreateSchedule {
    #[builder(into)]
    name: String,

    #[builder(into)]
    timezone: String,

    #[builder(default = true)]
    #[with]
    enabled: bool,

    #[builder(into)]
    description: Option<String>,
}

fn main() {
    let command = CreateSchedule::builder()
        .name("Primary")
        .timezone("America/Chicago")
        .description("Weekday coverage")
        .build();

    let paused = command.with_enabled(false);
    println!(
        "{} ({}) — enabled: {}, description: {}",
        paused.name,
        paused.timezone,
        paused.enabled,
        paused.description.as_deref().unwrap_or("none")
    );

    // Conditional options can be computed first, then supplied without
    // exposing or naming the builder's generated input-state types.
    let description: Option<String> = None;
    let secondary = CreateSchedule::builder()
        .name("Secondary")
        .timezone("UTC")
        .maybe_description(description)
        .build();

    assert!(secondary.enabled);
    assert!(secondary.description.is_none());
}
