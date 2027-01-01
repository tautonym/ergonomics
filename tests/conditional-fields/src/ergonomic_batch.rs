//! Feature-selected views, predicates, and keys share the active field layout.

pub trait Reading {
    fn value(&self) -> u8;
}

impl Reading for u8 {
    fn value(&self) -> u8 {
        *self
    }
}

#[derive(ease::FieldGroup, ease::Default)]
#[group(name = readings, item = &dyn Reading, count = READING_COUNT)]
pub struct Readings {
    #[cfg(feature = "telemetry")]
    #[default(7)]
    #[group(readings)]
    telemetry: u8,
    #[cfg(feature = "compression")]
    #[default(11)]
    #[group(readings)]
    compression: u8,
}

#[derive(ease::Default, ease::Validate, ease::Patch)]
#[validate(error = &'static str)]
#[patch(lookup(error = &'static str, pair))]
pub struct Limits {
    #[default(1)]
    #[validate(predicate = |value| *value > 0, error = "limit")]
    #[patch(key = "LIMIT", parse = Self::parse)]
    pub limit: u8,
    #[cfg(feature = "telemetry")]
    #[default(1)]
    #[validate(predicate = |value| *value > 0, error = "telemetry")]
    #[patch(key = "TELEMETRY", parse = Self::parse)]
    pub telemetry: u8,
}

#[ease::delegate(to = self)]
impl Limits {
    #[delegate(method = offset, args(3))]
    pub fn adjusted(&self) -> u16;

    fn offset(&self, extra: u8) -> u16 {
        u16::from(self.limit) + u16::from(extra)
    }

    fn parse(key: &'static str, text: &str) -> Result<u8, &'static str> {
        text.parse().map_err(|_| key)
    }
}
