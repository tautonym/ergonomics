//! Hidden handles, literal event markers, and one shared error message.

use std::sync::Arc;

/// A notification whose payload is available only through deliberate access.
#[derive(ergonomics::Debug)]
#[debug(explicit, named)]
pub struct Notification<T>(#[debug(skip)] T);

impl<T> Notification<T> {
    /// Keep the original payload without formatting or converting it.
    pub fn new(payload: T) -> Self {
        Self(payload)
    }

    /// Borrow the original payload explicitly.
    pub fn payload(&self) -> &T {
        &self.0
    }

    /// Recover the original payload without cloning.
    pub fn into_inner(self) -> T {
        self.0
    }
}

/// Shared subscription state with a named, non-exhaustive diagnostic view.
#[derive(ergonomics::Clone, ergonomics::Debug)]
#[debug(explicit, named)]
pub struct Notifications<T>(#[debug(skip)] Arc<T>);

impl<T> Notifications<T> {
    /// Share an existing resource without adding a formatting requirement.
    pub fn new(resource: Arc<T>) -> Self {
        Self(resource)
    }

    /// Borrow the underlying state explicitly.
    pub fn resource(&self) -> &T {
        &self.0
    }
}

/// Event kind stays visible, with the same flat output in both Debug modes.
#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub enum ListenEvent<T> {
    /// The subscription is ready.
    Connected,
    /// A payload is present; diagnostic formatting never inspects it.
    #[debug(literal = "Notification([redacted])")]
    Notification(Notification<T>),
    /// The application may have missed notifications.
    Gap,
}

/// A local TLS diagnostic model whose root material never enters formatting.
#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub enum Tls<T> {
    /// Public roots are selected.
    VerifyFull,
    /// Additional root material stays available only through deliberate access.
    #[debug(literal = "VerifyFullWithRoot([redacted])")]
    VerifyFullWithRoot(T),
    /// A local-only plaintext mode was explicitly selected.
    PlaintextLoopback,
}

/// Both formatting traits use the same fixed message for arbitrary payloads.
#[derive(ergonomics::Debug, ergonomics::Display)]
#[debug(display)]
#[display("[REDACTED]")]
pub struct Secret<T: ?Sized>(T);

impl<T> Secret<T> {
    /// Store an owned value without inspecting it.
    pub fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T: ?Sized> Secret<T> {
    /// Borrow plaintext explicitly; its subsequent use belongs to the caller.
    pub fn expose(&self) -> &T {
        &self.0
    }
}

/// Debug reuses Error's Display message without requiring traits on `E`.
#[derive(ergonomics::Debug, ergonomics::Error)]
#[debug(display)]
pub enum OperationError<E> {
    /// The operation exhausted its time allowance.
    #[error("operation deadline expired")]
    Deadline,
    /// The callback failed; match the variant to inspect its original error.
    #[error("operation callback failed")]
    Application(E),
}
