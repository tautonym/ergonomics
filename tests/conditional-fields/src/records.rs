#[derive(ease::Builder, ease::Default, ease::Access, ease::With, ease::Patch, ease::Validate)]
#[default(builder)]
#[validate(error = &'static str)]
pub struct Limits {
    #[cfg_attr(feature = "compression", builder(default = 8))]
    #[cfg_attr(not(feature = "compression"), builder(default = 4))]
    #[get(copy)]
    #[with]
    #[patch]
    #[validate(positive)]
    pub base: u8,
    #[cfg(feature = "telemetry")]
    #[cfg_attr(
        feature = "telemetry",
        cfg_attr(all(), builder(default = 12), get(copy), with, patch)
    )]
    pub samples: u8,
    #[cfg(feature = "compression")]
    #[builder(default = 16)]
    #[get(copy)]
    #[with]
    #[patch]
    pub block: u8,
    #[cfg(any())]
    #[builder(unknown_option)]
    #[validate(not_a_function)]
    pub unavailable: TypeThatDoesNotExist,
}

pub fn positive(value: &u8) -> Result<(), &'static str> {
    if *value == 0 { Err("zero") } else { Ok(()) }
}

#[derive(ease::Builder, ease::Default)]
pub struct Empty {
    #[cfg(any())]
    pub removed: u8,
}
