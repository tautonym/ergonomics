use ergonomics_reference::consumer::Topic;
use ergonomics_reference::reconfiguration::{ConsumerPolicy, ConsumerPolicyPatch};
fn main() {
    let topic = Topic::new("events").unwrap();
    let policy = ConsumerPolicy::builder().topic(&topic).build().unwrap();
    let _ = ConsumerPolicyPatch::new().max_records(0).apply(policy);
}
