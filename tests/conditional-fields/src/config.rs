//! One configuration declaration whose fields and defaults follow Cargo features.

#[derive(Debug, PartialEq, Eq, ease::Error)]
#[error("worker count must be positive")]
pub struct ConfigError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ease::Default, ease::EnumCode)]
#[code(catalog)]
pub enum Codec {
    #[default]
    #[code("plain")]
    Plain,
    #[cfg(feature = "compression")]
    #[code("compact")]
    Compact,
}

#[derive(
    ease::Builder, ease::Default, ease::Debug, ease::Access, ease::With, ease::Validate, ease::Patch,
)]
#[default(builder)]
#[debug(explicit)]
#[validate(error = ConfigError)]
#[patch(validate = Self::validate, error = ConfigError)]
pub struct Config {
    #[cfg_attr(feature = "compression", builder(default = 8))]
    #[cfg_attr(not(feature = "compression"), builder(default = 4))]
    #[debug(show)]
    #[get(copy)]
    #[with(validate = positive_workers, error = ConfigError)]
    #[validate(positive_workers)]
    #[patch]
    workers: u16,
    #[cfg(feature = "telemetry")]
    #[builder(default = 16)]
    #[debug(show)]
    #[get(copy)]
    #[with]
    #[patch]
    sample_limit: u16,
    #[cfg(feature = "compression")]
    #[builder(default = Codec::Plain)]
    #[debug(show)]
    #[get(copy)]
    #[with]
    #[patch]
    codec: Codec,
}

fn positive_workers(value: &u16) -> Result<(), ConfigError> {
    if *value == 0 {
        Err(ConfigError)
    } else {
        Ok(())
    }
}
