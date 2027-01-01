#[derive(ergonomics::Validate)]
#[validate(error = (), check(check))]
struct Record<#[validate(check)] T>(T);

fn main() {}
