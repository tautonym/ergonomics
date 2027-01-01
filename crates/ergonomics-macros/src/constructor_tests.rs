use super::*;

fn error(input: TokenStream) -> String {
    expand(TokenStream::new(), input).unwrap_err().to_string()
}

#[path = "constructor_tests/signatures.rs"]
mod signatures;

#[path = "constructor_tests/attributes.rs"]
mod attributes;

#[path = "constructor_tests/opaque_inputs.rs"]
mod opaque_inputs;
#[path = "constructor_tests/opaque_rejections.rs"]
mod opaque_rejections;
#[path = "constructor_tests/opaque_support.rs"]
mod opaque_support;

#[path = "constructor_tests/generic_boundaries.rs"]
mod generic_boundaries;
#[path = "constructor_tests/generic_preservation.rs"]
mod generic_preservation;
#[path = "constructor_tests/generic_signatures.rs"]
mod generic_signatures;
#[path = "constructor_tests/generic_support.rs"]
mod generic_support;

#[path = "constructor_tests/result_aliases.rs"]
mod result_aliases;
