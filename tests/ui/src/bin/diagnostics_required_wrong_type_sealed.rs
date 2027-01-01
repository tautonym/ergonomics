use ergonomics_reference::transport::__ergonomics_function_prepare_frame::{Required_payload, Set};

struct Local;

// Set<&[u8]> is sealed for &[u8], not for an unrelated local payload type.
impl<'a> Required_payload<&'a Local> for Set<&'a [u8]> {
    fn resolve_required(self) -> &'a Local {
        &Local
    }
}

fn main() {}
