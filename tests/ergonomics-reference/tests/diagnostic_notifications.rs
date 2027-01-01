use ergonomics_reference::diagnostic_notifications::{
    ListenEvent, Notification, Notifications, OperationError, Secret, Tls,
};
use std::{error::Error, fmt, sync::Arc};

struct Payload {
    value: String,
}

struct HiddenHandle(&'static str);

impl fmt::Debug for HiddenHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(self.0).finish_non_exhaustive()
    }
}

#[test]
fn hidden_handles_match_native_named_formatting_and_preserve_identity() {
    let resource = Arc::new(Payload {
        value: "private channel".into(),
    });
    let subscription = Notifications::new(Arc::clone(&resource));
    let cloned = subscription.clone();
    let notification = Notification::new(Payload {
        value: "private payload".into(),
    });

    for (generated, handwritten) in [
        (
            format!("{notification:?}"),
            format!("{:?}", HiddenHandle("Notification")),
        ),
        (
            format!("{notification:#?}"),
            format!("{:#?}", HiddenHandle("Notification")),
        ),
        (
            format!("{subscription:?}"),
            format!("{:?}", HiddenHandle("Notifications")),
        ),
        (
            format!("{subscription:#?}"),
            format!("{:#?}", HiddenHandle("Notifications")),
        ),
    ] {
        assert_eq!(generated, handwritten);
    }
    assert!(std::ptr::eq(subscription.resource(), resource.as_ref()));
    assert!(std::ptr::eq(cloned.resource(), resource.as_ref()));
    assert_eq!(Arc::strong_count(&resource), 3);
    assert_eq!(notification.payload().value, "private payload");
    assert_eq!(notification.into_inner().value, "private payload");
}

struct EventView<'a, T>(&'a ListenEvent<T>);

impl<T> fmt::Debug for EventView<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            ListenEvent::Connected => "Connected",
            ListenEvent::Notification(_) => "Notification([redacted])",
            ListenEvent::Gap => "Gap",
        })
    }
}

#[test]
fn event_literals_preserve_handwritten_flat_output_in_both_debug_modes() {
    let event = ListenEvent::Notification(Notification::new(Payload {
        value: "do not log this".into(),
    }));
    assert_eq!(format!("{event:?}"), "Notification([redacted])");
    let handwritten = EventView(&event);
    assert_eq!(format!("{event:?}"), format!("{handwritten:?}"));
    assert_eq!(format!("{event:#?}"), format!("{handwritten:#?}"));
    assert_eq!(format!("{event:#?}"), "Notification([redacted])");
    assert_eq!(
        format!("{:?}", ListenEvent::<Payload>::Connected),
        "Connected"
    );
    assert_eq!(format!("{:?}", ListenEvent::<Payload>::Gap), "Gap");
    let ListenEvent::Notification(notification) = event else {
        panic!("formatting must leave the original event intact");
    };
    assert_eq!(notification.into_inner().value, "do not log this");
}

struct TlsView<'a, T>(&'a Tls<T>);

impl<T> fmt::Debug for TlsView<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            Tls::VerifyFull => "VerifyFull",
            Tls::VerifyFullWithRoot(_) => "VerifyFullWithRoot([redacted])",
            Tls::PlaintextLoopback => "PlaintextLoopback",
        })
    }
}

#[test]
fn tls_literals_preserve_every_variant_and_the_original_root_material() {
    let modes = [
        Tls::VerifyFull,
        Tls::VerifyFullWithRoot(Payload {
            value: "private root material".into(),
        }),
        Tls::PlaintextLoopback,
    ];
    for mode in &modes {
        let handwritten = TlsView(mode);
        assert_eq!(format!("{mode:?}"), format!("{handwritten:?}"));
        assert_eq!(format!("{mode:#?}"), format!("{handwritten:#?}"));
        assert_eq!(format!("{mode:*>48.4?}"), format!("{handwritten:*>48.4?}"));
    }
    let [_, Tls::VerifyFullWithRoot(root), _] = modes else {
        panic!("formatting must leave the selected mode intact");
    };
    assert_eq!(root.value, "private root material");
}

#[test]
fn secret_debug_reuses_display_without_payload_formatting_bounds() {
    let secret = Secret::new(Payload {
        value: "original credential".into(),
    });
    assert_eq!(format!("{secret:?}"), "[REDACTED]");
    assert_eq!(format!("{secret:#?}"), format!("{secret:#}"));
    assert_eq!(secret.expose().value, "original credential");
}

#[test]
fn operation_messages_and_sources_exclude_arbitrary_application_errors() {
    let error = OperationError::Application(Payload {
        value: "private application details".into(),
    });
    assert_eq!(format!("{error:?}"), "operation callback failed");
    assert_eq!(format!("{error:#?}"), error.to_string());
    assert!(error.source().is_none());
    let OperationError::Application(payload) = error else {
        panic!("formatting must leave the original error intact");
    };
    assert_eq!(payload.value, "private application details");
    assert_eq!(
        format!("{:?}", OperationError::<Payload>::Deadline),
        "operation deadline expired"
    );
}
