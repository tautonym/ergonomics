use ergonomics_reference::consumer::Topic;
use ergonomics_reference::reconfiguration::ConsumerPolicyPatch;
fn main() {
    let topic = Topic::new("events").unwrap();
    let _ = ConsumerPolicyPatch::new().topic(&topic);
}
