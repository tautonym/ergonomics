use super::options::{one_attribute, require_list};
use syn::{Data, DeriveInput, Error, Field, Fields, LitStr, Token, Variant};

pub(super) struct Shapes<'a> {
    pub(super) items: Vec<Shape<'a>>,
}

pub(super) struct Shape<'a> {
    pub(super) fields: &'a Fields,
    pub(super) literal: Option<LitStr>,
}

impl<'a> Shapes<'a> {
    pub(super) fn parse(input: &'a DeriveInput) -> syn::Result<Self> {
        let items = match &input.data {
            Data::Struct(data) => vec![Shape {
                fields: &data.fields,
                literal: None,
            }],
            Data::Enum(data) => data
                .variants
                .iter()
                .map(|variant| {
                    Ok(Shape {
                        fields: &variant.fields,
                        literal: literal(variant)?,
                    })
                })
                .collect::<syn::Result<_>>()?,
            Data::Union(_) => unreachable!("validated struct or enum"),
        };
        Ok(Self { items })
    }

    pub(super) fn native(&self) -> impl Iterator<Item = &'a Fields> + '_ {
        self.items
            .iter()
            .filter(|shape| shape.literal.is_none())
            .map(|shape| shape.fields)
    }

    pub(super) fn fields(&self) -> Vec<&'a Field> {
        self.native().flat_map(|fields| fields.iter()).collect()
    }
}

fn literal(variant: &Variant) -> syn::Result<Option<LitStr>> {
    let Some(attribute) = one_attribute(&variant.attrs, "variant")? else {
        return Ok(None);
    };
    require_list(
        attribute,
        "expected #[debug(literal = \"...\")] on an enum variant",
    )?;
    let mut literal = None;
    attribute.parse_nested_meta(|meta| {
        if !meta.path.is_ident("literal") {
            return Err(meta.error("unknown Debug variant option; expected literal = \"...\""));
        }
        if literal.is_some() {
            return Err(meta.error("duplicate Debug literal option"));
        }
        let message = "Debug literal requires a string literal; use literal = \"...\"";
        if !meta.input.peek(Token![=]) {
            return Err(meta.error(message));
        }
        literal = Some(
            meta.value()?
                .parse::<LitStr>()
                .map_err(|_| meta.error(message))?,
        );
        Ok(())
    })?;
    if literal.is_none() {
        return Err(Error::new_spanned(
            attribute,
            "empty Debug variant policy; select literal = \"...\"",
        ));
    }
    for field in &variant.fields {
        if let Some(attribute) = field
            .attrs
            .iter()
            .find(|attribute| attribute.path().is_ident("debug"))
        {
            return Err(Error::new_spanned(
                attribute,
                "Debug literal formats the whole variant; field #[debug(...)] policies are not allowed",
            ));
        }
    }
    Ok(literal)
}
