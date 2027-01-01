use ergonomics_reference::consumer::Topic;
use ergonomics_reference::reconfiguration::{ConsumerPolicy, ConsumerPolicyPatch};
fn escape() -> ConsumerPolicy<'static> {
    let topic = Topic::new("events").unwrap();
    let policy = ConsumerPolicy::builder().topic(&topic).build().unwrap();
    ConsumerPolicyPatch::new()
        .max_records(8)
        .try_apply(policy)
        .unwrap()
}
fn main() {
    let _ = escape();
}
