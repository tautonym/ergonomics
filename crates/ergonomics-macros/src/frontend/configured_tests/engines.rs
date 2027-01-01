use super::prepare;

type Engine = fn(syn::DeriveInput) -> syn::Result<proc_macro2::TokenStream>;

#[test]
fn configured_members_reach_every_derive_engine_without_relaxing_raw_guards() {
    let ordinary = "struct Record<T> { #[cfg(feature = \"selected\")] value: T }";
    let cases: [(&str, Engine, &str); 21] = [
        ("Debug", crate::debug::expand, ordinary),
        ("Default", crate::defaults::expand, ordinary),
        ("PartialOrd", crate::ordering::expand_partial_ord, ordinary),
        ("Ord", crate::ordering::expand_ord, ordinary),
        ("PartialEq", crate::equality::expand_partial_eq, ordinary),
        ("Eq", crate::equality::expand_eq, ordinary),
        ("Hash", crate::equality::expand_hash, ordinary),
        ("Clone", crate::ownership::expand_clone, ordinary),
        ("Copy", crate::ownership::expand_copy, ordinary),
        (
            "Value",
            crate::value::expand,
            "#[value(from)] struct Record(#[cfg(all())] u8);",
        ),
        (
            "Validated",
            crate::validated::expand,
            "#[validated(validate(check), error = Error)] struct Record(#[cfg(all())] u8);",
        ),
        (
            "Validate",
            crate::validate::expand,
            "#[validate(error = Error, check(check))] struct Record { #[cfg(all())] value: u8 }",
        ),
        (
            "Display",
            crate::display::expand,
            "#[display(\"{value}\")] struct Record { #[cfg(all())] value: u8 }",
        ),
        (
            "Error",
            crate::error::expand,
            "#[error(\"{value}\")] struct Failure { #[cfg(all())] value: u8 }",
        ),
        (
            "Variants",
            crate::variants::expand,
            "enum Event { #[cfg(all())] #[variant(is)] Ready }",
        ),
        (
            "Access",
            crate::access::expand,
            "struct Record { #[cfg(all())] #[get] value: u8 }",
        ),
        (
            "FieldGroup",
            crate::field_group::expand,
            "#[group(name = values, item = &u8)] struct Record { #[cfg(all())] #[group(values)] value: u8 }",
        ),
        ("Builder", crate::builder::expand, ordinary),
        (
            "With",
            crate::with::expand,
            "struct Record { #[cfg(all())] #[with] value: u8 }",
        ),
        (
            "Patch",
            crate::patch::expand,
            "struct Record { #[cfg(all())] #[patch] value: u8 }",
        ),
        (
            "EnumCode",
            crate::enum_code::expand,
            "#[code(catalog)] enum Event { #[cfg(all())] #[code(\"ready\")] Ready }",
        ),
    ];
    for (name, expand, source) in cases {
        let input: syn::DeriveInput = ::syn::parse_str(source).unwrap();
        assert!(
            expand(input.clone()).is_err(),
            "raw {name} must retain its guard"
        );
        assert!(
            expand(prepare(input)).is_ok(),
            "configured {name} must expand"
        );
    }
}

#[test]
fn prepared_inputs_do_not_make_attribute_builder_routes_permissive() {
    for source in [
        "fn create(#[cfg(all())] value: u8) -> u8 { value }",
        "impl Record { #[builder] fn new(#[cfg(all())] value: u8) -> Self { Self(value) } }",
        "impl Record { #[builder] fn set(&mut self, #[cfg(all())] value: u8) { self.0 = value; } }",
    ] {
        let input = source.parse().unwrap();
        let error = crate::frontend::expand_builder(proc_macro2::TokenStream::new(), input)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("conditional") || error.contains("cfg"),
            "{error}"
        );
    }
}
