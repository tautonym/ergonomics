use ergonomics_reference::listener_registry::{ListenerConfig, ListenerRegistry, RegistryError};
use std::future::Future;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

fn main() -> Result<(), RegistryError> {
    let mut registry = ListenerRegistry::new();
    registry
        .register_builder()
        .name("events")
        .config(ListenerConfig { max_in_flight: 8 })
        .channel("work_done")
        .retry_delay(Duration::from_secs(3))
        .call()?;
    let future = registry
        .register_after_builder()
        .ready(std::future::ready(()))
        .name("audit")
        .config(ListenerConfig { max_in_flight: 2 })
        .channel("audit_ready")
        .call();
    match std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(result) => {
            result?;
        }
        Poll::Pending => panic!("the supplied prerequisite is immediately ready"),
    }
    for registration in registry.into_registrations_builder().sorted(true).call() {
        println!(
            "{} -> {} (retry {:?})",
            registration.name, registration.channel, registration.retry_delay
        );
    }
    Ok(())
}
