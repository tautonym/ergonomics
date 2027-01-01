#![deny(warnings)]
#![forbid(unsafe_code)]

struct Token(Vec<u8>);

impl AsRef<[u8]> for Token {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

#[path = "builder_diagnostics/async_calls.rs"]
mod async_calls;
#[path = "builder_diagnostics/named_calls.rs"]
mod named_calls;
#[path = "builder_diagnostics/opaque_outputs.rs"]
mod opaque_outputs;
#[path = "builder_diagnostics/required_resolution.rs"]
mod required_resolution;
