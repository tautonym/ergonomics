//! The four new surfaces compose in an independent consumer.

pub trait Component {
    fn size(&self) -> usize;
}

pub struct Borrowed<'a>(&'a str);

impl Component for Borrowed<'_> {
    fn size(&self) -> usize {
        self.0.len()
    }
}

#[derive(ergonomics::FieldGroup)]
#[group(name = components, item = &dyn Component, count = COMPONENT_COUNT)]
pub struct Components<'a> {
    #[group(components)]
    item: Borrowed<'a>,
}

#[derive(ergonomics::Validate, ergonomics::Patch)]
#[validate(error = &'static str)]
#[patch(lookup(error = &'static str, pair))]
pub struct Limits {
    #[validate(predicate = |value| *value != 0, error = "zero")]
    #[patch(key = "LIMIT", parse = Self::parse)]
    count: u8,
}

#[ergonomics::delegate(to = self)]
impl Limits {
    #[delegate(method = plus, args(2))]
    pub fn augmented(&self) -> u16;

    fn plus(&self, value: u8) -> u16 {
        u16::from(self.count) + u16::from(value)
    }

    fn parse(key: &'static str, text: &str) -> Result<u8, &'static str> {
        text.parse().map_err(|_| key)
    }
}

pub fn exercise(text: &str) -> Result<(u16, usize, usize), &'static str> {
    let components = Components {
        item: Borrowed(text),
    };
    let patch = LimitsPatch::try_from_pair("LIMIT", "4")?.ok_or("unknown")?;
    let limits = patch.apply(Limits { count: 1 });
    limits.validate()?;
    Ok((
        limits.augmented(),
        Components::COMPONENT_COUNT,
        components.components()[0].size(),
    ))
}
