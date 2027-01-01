use ergonomics_reference::diagnostic_notifications::{
    ListenEvent, Notification, Notifications, OperationError, Secret, Tls,
};
use std::sync::Arc;

fn main() {
    let notifications = Notifications::new(Arc::new("private connection"));
    let notification = Notification::new("private channel payload");
    let event = ListenEvent::Notification(notification);
    let error = OperationError::Application("private callback details");
    let secret = Secret::new("private credential");
    let tls = Tls::VerifyFullWithRoot("private root material");

    assert_eq!(format!("{notifications:?}"), "Notifications { .. }");
    assert_eq!(format!("{event:?}"), "Notification([redacted])");
    assert_eq!(format!("{event:#?}"), "Notification([redacted])");
    assert_eq!(format!("{tls:#?}"), "VerifyFullWithRoot([redacted])");
    assert_eq!(format!("{error:?}"), "operation callback failed");
    assert_eq!(format!("{secret:?}"), "[REDACTED]");

    println!("{notifications:?}");
    println!("{event:?}");
    println!("{tls:#?}");
    println!("{error:?}");
    println!("{secret:?}");
}
