use core::marker::PhantomData;

pub struct Opaque;

#[derive(
    ease::Clone,
    ease::Copy,
    ease::Default,
    ease::Debug,
    ease::PartialEq,
    ease::Eq,
    ease::Hash,
    ease::PartialOrd,
    ease::Ord,
)]
pub struct Key {
    #[default(2)]
    pub number: u8,
    #[cfg(feature = "telemetry")]
    #[default(3)]
    pub metric: u8,
    #[cfg(feature = "compression")]
    #[default(5)]
    pub codec: u8,
}

#[derive(ease::Clone, ease::Copy, ease::Default, ease::Debug)]
#[debug(explicit)]
pub struct Handle<T> {
    #[default(7)]
    #[debug(show)]
    pub number: u8,
    #[cfg(feature = "telemetry")]
    #[debug(show)]
    pub payload: T,
    #[debug(skip)]
    pub marker: PhantomData<fn() -> T>,
}

#[derive(ease::Debug)]
#[debug(explicit)]
pub struct Diagnostic {
    #[cfg_attr(feature = "telemetry", cfg_attr(all(), debug(show)))]
    #[cfg_attr(not(feature = "telemetry"), debug(redact))]
    pub detail: u8,
    #[cfg(feature = "compression")]
    #[debug(redact)]
    pub codec: Opaque,
}
