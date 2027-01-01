use ergonomics_reference::transport::__ergonomics_function_prepare_frame::{
    Field_payload, Missing, Required_payload,
};

struct Local;
struct CustomState;

// The locally owned trait argument makes this cross-crate impl eligible under
// the orphan rules. The private seal must still reject a missing input.
impl<'a> Required_payload<&'a Local> for Missing<Field_payload> {
    fn resolve_required(self) -> &'a Local {
        &Local
    }
}

// Owning the state type must not permit fabricating a supplied required input.
impl<'a> Required_payload<&'a Local> for CustomState {
    fn resolve_required(self) -> &'a Local {
        &Local
    }
}

fn main() {}
