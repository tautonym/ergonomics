use ergonomics_reference::decision_protocol::{decode_decision, DecisionDecodeError};

fn escaped_error() -> DecisionDecodeError<'static> {
    let input = String::from("unknown");
    decode_decision(&input, None).err().unwrap()
}

fn main() {
    let _ = escaped_error();
}
