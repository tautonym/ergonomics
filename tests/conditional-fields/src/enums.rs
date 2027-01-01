#[derive(
    ease::Clone, ease::Copy, ease::Debug, ease::PartialEq, ease::Eq, ease::Default, ease::EnumCode,
)]
#[code(catalog, display, from_str)]
#[repr(i16)]
pub enum Mode {
    #[cfg_attr(not(feature = "telemetry"), default)]
    #[code("base", alias = "b")]
    Base = -9,
    #[cfg(feature = "telemetry")]
    #[default]
    #[code("metrics")]
    Metrics = 7,
    #[cfg(feature = "compression")]
    #[code("packed")]
    Packed = 42,
    #[cfg(any())]
    #[default]
    #[code("base")]
    Removed = 99,
}

#[derive(ease::Variants, ease::Debug)]
pub enum Event<T> {
    #[variant(is, as_ref, try_into)]
    Data {
        #[cfg(feature = "telemetry")]
        attempts: u8,
        value: T,
        #[cfg(feature = "compression")]
        encoded: bool,
    },
    #[cfg(feature = "telemetry")]
    #[variant(is)]
    Tick,
    #[variant(is)]
    Idle,
}

#[derive(ease::Access)]
pub struct Tuple<T>(
    #[cfg(feature = "telemetry")] pub u8,
    #[get(name = value)]
    #[into(name = into_value)]
    pub T,
    #[cfg(feature = "compression")] pub bool,
);
