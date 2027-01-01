use ergonomics::Display;

#[derive(Display)]
#[display("{0}:{1}")]
struct TupleLine(char, u16);

#[derive(Display)]
#[display(transparent)]
struct Number(u32);

#[path = "display/generics.rs"]
mod generics;
#[path = "display/names_and_hygiene.rs"]
mod names_and_hygiene;
#[path = "display/ownership_and_errors.rs"]
mod ownership_and_errors;
#[path = "display/pointers_and_transparency.rs"]
mod pointers_and_transparency;
#[path = "display/templates.rs"]
mod templates;
