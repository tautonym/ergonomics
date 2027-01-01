use ergonomics_reference::consumer::Topic;
use ergonomics_reference::consumer_registry::ConsumerRegistry;
fn main() {
    let mut registry = ConsumerRegistry::new();
    {
        let topic = Topic::new("orders.created").unwrap();
        registry.register("billing", &topic).unwrap();
    }
    let _topic = registry.topic("billing").unwrap();
}
