use ergonomics_reference::listener_registry::{ListenerConfig, ListenerRegistry, RegistryError};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

fn config() -> ListenerConfig {
    ListenerConfig { max_in_flight: 8 }
}

#[test]
fn direct_and_named_registration_have_identical_results() {
    let mut direct = ListenerRegistry::new();
    let mut named = ListenerRegistry::new();
    let first = direct
        .register(
            "events".into(),
            config(),
            "work_done".into(),
            Duration::from_secs(2),
        )
        .unwrap();
    let second = named
        .register_builder()
        .channel("work_done")
        .config(config())
        .name("events")
        .call()
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(second.retry_delay, ListenerRegistry::DEFAULT_RETRY_DELAY);
    assert_eq!(named.len(), 1);
}

#[test]
fn failed_registration_never_changes_the_registry() {
    let mut registry = ListenerRegistry::new();
    registry
        .register_builder()
        .name("existing")
        .config(config())
        .channel("work_done")
        .call()
        .unwrap();
    let cases = [
        ("", "work_done", 8, 2, RegistryError::EmptyName),
        ("new", "", 8, 2, RegistryError::EmptyChannel),
        ("new", "work_done", 0, 2, RegistryError::ZeroConcurrency),
        ("new", "work_done", 8, 0, RegistryError::ZeroRetryDelay),
        (
            "existing",
            "work_done",
            8,
            2,
            RegistryError::DuplicateName {
                name: "existing".into(),
            },
        ),
    ];
    for (name, channel, maximum, delay, expected) in cases {
        let result = registry
            .register_builder()
            .name(name)
            .channel(channel)
            .config(ListenerConfig {
                max_in_flight: maximum,
            })
            .retry_delay(Duration::from_secs(delay))
            .call();
        assert_eq!(result.unwrap_err(), expected);
        assert_eq!(registry.len(), 1);
        assert_eq!(
            registry
                .lookup_builder()
                .name("existing")
                .call()
                .unwrap()
                .channel,
            "work_done"
        );
    }
}

#[test]
fn lookup_returns_the_exact_stored_value_and_releases_the_search_text() {
    let mut registry = ListenerRegistry::new();
    registry
        .register_builder()
        .name("events")
        .config(config())
        .channel("done")
        .call()
        .unwrap();
    let name = String::from("events");
    let found = registry
        .lookup_builder()
        .name(name.as_str())
        .call()
        .unwrap();
    drop(name);
    assert!(std::ptr::eq(found, registry.lookup("events").unwrap()));
}

#[test]
fn unfinished_registration_releases_the_mutable_receiver_without_inserting() {
    let mut registry = ListenerRegistry::new();
    drop(
        registry
            .register_builder()
            .name("abandoned")
            .config(config()),
    );
    assert!(registry.is_empty());
    registry
        .register_builder()
        .name("accepted")
        .config(config())
        .channel("done")
        .call()
        .unwrap();
    assert_eq!(registry.len(), 1);
}

#[test]
fn consuming_completion_returns_the_authored_order_and_owned_strings() {
    let mut registry = ListenerRegistry::new();
    let name = String::from("zulu");
    let pointer = name.as_ptr();
    registry
        .register_builder()
        .name(name)
        .config(config())
        .channel("one")
        .call()
        .unwrap();
    registry
        .register_builder()
        .name("alpha")
        .config(config())
        .channel("two")
        .retry_delay(Duration::from_secs(7))
        .call()
        .unwrap();
    let entries = registry.into_registrations_builder().sorted(true).call();
    assert_eq!(
        entries
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>(),
        ["alpha", "zulu"]
    );
    assert_eq!(entries[1].name.as_ptr(), pointer);
    assert_eq!(entries[0].retry_delay, Duration::from_secs(7));
}

struct PendingOnce(Arc<AtomicUsize>);
impl Future for PendingOnce {
    type Output = ();
    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
            context.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }
}

#[test]
fn async_registration_waits_for_its_prerequisite_and_cancellation_inserts_nothing() {
    let mut registry = ListenerRegistry::new();
    let polls = Arc::new(AtomicUsize::new(0));
    drop(
        registry
            .register_after_builder()
            .ready(PendingOnce(polls.clone()))
            .name("unpolled")
            .config(config())
            .channel("done")
            .call(),
    );
    assert_eq!(polls.load(Ordering::SeqCst), 0);
    assert!(registry.is_empty());
    {
        let mut pending = std::pin::pin!(registry
            .register_after_builder()
            .ready(PendingOnce(polls.clone()))
            .name("cancelled")
            .config(config())
            .channel("done")
            .call());
        assert!(pending
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending());
    }
    assert_eq!(polls.load(Ordering::SeqCst), 1);
    assert!(registry.is_empty());
    let polls = Arc::new(AtomicUsize::new(0));
    {
        let mut future = std::pin::pin!(registry
            .register_after_builder()
            .ready(PendingOnce(polls.clone()))
            .name("ready")
            .config(config())
            .channel("done")
            .call());
        let mut context = Context::from_waker(Waker::noop());
        assert!(future.as_mut().poll(&mut context).is_pending());
        let Poll::Ready(Ok(registration)) = future.as_mut().poll(&mut context) else {
            panic!("second poll must register")
        };
        assert_eq!(registration.name, "ready");
    }
    assert_eq!(polls.load(Ordering::SeqCst), 2);
    assert_eq!(registry.len(), 1);
}
