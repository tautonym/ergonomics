#![no_std]

pub mod access_optional;
pub mod access_tuple;
pub mod checked_with;
pub mod const_access;
pub mod constructor_aliases;
pub mod constructor_builder_inputs;
pub mod debug;
pub mod debug_adoption;
pub mod debug_formatting;
pub mod debug_policies;
pub mod debug_presentation;
pub mod debug_variant_literals;
pub mod delegation;
pub mod enum_catalog;
pub mod enum_codes;
pub mod ergonomic_batch;
pub mod error_conversions;
pub mod extensions;
pub mod extensions_async;
pub mod forwarding;
pub mod function_builder_inputs;
pub mod generic_constructors;
pub mod method_builder_inputs;
pub mod method_builders;
pub mod methods;
pub mod methods_async;
pub mod methods_generic;
pub mod opaque_outputs;
pub mod owner_checked_with;
pub mod patch_lookup;
pub mod patches;
pub mod pinned_delegation;
pub mod record_validation;
pub mod shared_defaults;
pub mod trait_delegation;
pub mod validated;

use ergonomics::{Access, Builder, Variants, With};

#[derive(Access, Builder, With)]
pub struct Packet<'a, const N: usize> {
    #[get(copy)]
    #[into]
    payload: &'a [u8; N],
    #[builder(default = 1)]
    #[get(copy)]
    #[with(const_fn)]
    priority: u8,
    #[get]
    tag: Option<&'a str>,
}

pub fn make_packet<const N: usize>(payload: &[u8; N]) -> Packet<'_, N> {
    Packet::builder()
        .payload(payload)
        .tag("sample")
        .build()
        .with_priority(2)
}

pub fn inspect<const N: usize>(packet: &Packet<'_, N>) -> (usize, u8, bool) {
    (
        packet.payload().len(),
        packet.priority(),
        packet.tag().is_some(),
    )
}

pub fn extract_payload<'a, const N: usize>(packet: Packet<'a, N>) -> &'a [u8; N] {
    packet.into_payload()
}

#[derive(Access)]
pub struct View<T> {
    #[get(deref)]
    value: T,
    #[get(clone)]
    retained: T,
}

pub fn view<T: core::ops::Deref>(record: &View<T>) -> &T::Target {
    record.value()
}

pub fn retain<T: Clone>(record: &View<T>) -> T {
    record.clone_retained()
}

#[ergonomics::builder]
pub fn checksum<'a, const N: usize>(payload: &'a [u8; N], #[builder(default = 0)] seed: u8) -> u8 {
    payload
        .iter()
        .fold(seed, |sum, value| sum.wrapping_add(*value))
}

pub fn checksum_packet<const N: usize>(payload: &[u8; N]) -> u8 {
    checksum_builder().payload(payload).call()
}

#[ergonomics::builder]
pub async fn select_byte<'a, const N: usize>(
    payload: &'a [u8; N],
    #[builder(default = 0)] index: usize,
) -> Option<&'a u8> {
    payload.get(index)
}

pub async fn first_byte<const N: usize>(payload: &[u8; N]) -> Option<&u8> {
    select_byte_builder().payload(payload).call().await
}

#[derive(Variants)]
pub enum PacketEvent<'a, const N: usize> {
    #[variant(is, as_ref, try_into)]
    Packet(Packet<'a, N>),
    #[variant(is, as_ref, try_into)]
    Lag { committed: u64, received: u64 },
    #[variant(is, as_ref, try_into)]
    Closed,
}

pub fn inspect_event<const N: usize>(event: &PacketEvent<'_, N>) -> Option<usize> {
    event.as_packet().map(|packet| packet.payload().len())
}

pub fn extract_packet<'a, const N: usize>(
    event: PacketEvent<'a, N>,
) -> Result<Packet<'a, N>, PacketEvent<'a, N>> {
    event.try_into_packet()
}

pub fn lag<'a, const N: usize>(event: &'a PacketEvent<'_, N>) -> Option<(&'a u64, &'a u64)> {
    event.as_lag()
}

#[derive(Debug, ergonomics::Error)]
#[error("invalid byte {0:02x}")]
pub struct DecodeError(pub u8);

#[derive(Debug, ergonomics::Error)]
#[error("packet {index}: {cause}")]
pub struct PacketError {
    pub index: usize,
    #[source]
    pub cause: DecodeError,
}

#[derive(Debug, ergonomics::Error)]
#[error(transparent)]
pub struct TransportError(#[from] pub PacketError);

#[derive(Debug, ergonomics::Error)]
#[error("borrowed cause: {cause}")]
pub struct BorrowedFailure<'a> {
    #[source(deref)]
    pub cause: &'a DecodeError,
}

#[derive(ergonomics::Display)]
#[display("packet {sequence}: {bytes:x?}")]
pub struct PacketDescription<'a, const N: usize> {
    pub sequence: u64,
    pub bytes: &'a [u8; N],
}

pub fn describe_packet<const N: usize>(
    writer: &mut impl core::fmt::Write,
    packet: &PacketDescription<'_, N>,
) -> core::fmt::Result {
    write!(writer, "{packet}")
}

pub fn wrap_packet_error(error: PacketError) -> TransportError {
    error.into()
}

pub fn borrow_source<'e>(
    error: &'e BorrowedFailure<'_>,
) -> Option<&'e (dyn core::error::Error + 'static)> {
    core::error::Error::source(error)
}

#[derive(Debug, ergonomics::Value, ergonomics::Display)]
#[value(
    try_from = Self::new,
    from_str = Self::parse_decimal,
    error = DecodeError,
    as_ref,
    into_inner,
)]
#[display(transparent)]
pub struct NonzeroByte(u8);

impl NonzeroByte {
    pub fn new(value: u8) -> Result<Self, DecodeError> {
        if value == 0 {
            Err(DecodeError(value))
        } else {
            Ok(Self(value))
        }
    }

    pub fn parse_decimal(value: &str) -> Result<Self, DecodeError> {
        let value = value.parse::<u8>().map_err(|_| DecodeError(0))?;
        Self::new(value)
    }
}

#[derive(ergonomics::Value)]
#[value(from, as_ref(deref), into_inner)]
pub struct ByteView<'a>(&'a [u8]);

pub fn checked_byte(value: u8) -> Result<NonzeroByte, DecodeError> {
    value.try_into()
}

pub fn parse_byte(value: &str) -> Result<NonzeroByte, DecodeError> {
    value.parse()
}

pub fn byte_view<'a>(value: &'a ByteView<'_>) -> &'a [u8] {
    value.as_ref()
}

pub struct CheckedPacket<'a, T: ?Sized, const N: usize> {
    context: &'a T,
    bytes: &'a [u8; N],
    priority: u8,
}

#[ergonomics::builder]
impl<'a, T: ?Sized, const N: usize> CheckedPacket<'a, T, N>
where
    T: 'a,
{
    #[builder]
    pub fn checked(
        context: &'a T,
        payload: &'a [u8; N],
        #[builder(default = N)] maximum: usize,
        #[builder(default = 1)] priority: u8,
    ) -> Result<Self, DecodeError> {
        if N > maximum || priority == 0 {
            return Err(DecodeError(priority));
        }
        Ok(Self {
            context,
            bytes: payload,
            priority,
        })
    }
}

pub fn checked_packet<'a, T: ?Sized, const N: usize>(
    context: &'a T,
    payload: &'a [u8; N],
) -> Result<CheckedPacket<'a, T, N>, DecodeError> {
    CheckedPacket::builder()
        .context(context)
        .payload(payload)
        .build()
}

pub fn inspect_checked_packet<'a, T: ?Sized, const N: usize>(
    packet: &CheckedPacket<'a, T, N>,
) -> (&'a T, &'a [u8; N], u8) {
    (packet.context, packet.bytes, packet.priority)
}

mod capabilities;
pub use capabilities::*;

#[deny(warnings)]
pub mod private_bound_policies;
