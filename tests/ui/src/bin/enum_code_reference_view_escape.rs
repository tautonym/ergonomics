use ergonomics_reference::consumer::Decision;
use ergonomics_reference::decision_protocol::{decision_view, DecisionView};

fn escaped_view() -> DecisionView<'static> {
    let decision = Decision::Retry(String::from("temporarily unavailable"));
    decision_view(&decision)
}

fn main() {
    let _ = escaped_view();
}
