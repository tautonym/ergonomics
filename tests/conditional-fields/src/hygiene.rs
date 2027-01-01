#![no_implicit_prelude]

extern crate core;
extern crate ease;

#[derive(ease::Access, ease::With)]
pub struct Envelope {
    #[get(copy)]
    #[with]
    pub code: core::primitive::u8,
    #[cfg(feature = "telemetry")]
    #[get(copy)]
    pub metric: core::primitive::u8,
    #[cfg(feature = "compression")]
    #[get(copy)]
    pub packed: core::primitive::bool,
}

pub fn exercise() -> (core::primitive::u8, core::primitive::bool) {
    let value = Envelope {
        code: 3,
        #[cfg(feature = "telemetry")]
        metric: 9,
        #[cfg(feature = "compression")]
        packed: true,
    }
    .with_code(7);
    #[cfg(feature = "telemetry")]
    let metrics_ok = value.metric() == 9;
    #[cfg(not(feature = "telemetry"))]
    let metrics_ok = true;
    #[cfg(feature = "compression")]
    let packed_ok = value.packed();
    #[cfg(not(feature = "compression"))]
    let packed_ok = true;
    (value.code(), metrics_ok && packed_ok)
}
