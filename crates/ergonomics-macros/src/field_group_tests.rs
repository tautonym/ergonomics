use super::expand;

fn expansion(source: &str) -> syn::Result<proc_macro2::TokenStream> {
    expand(syn::parse_str(source).expect("valid Rust declaration"))
}

#[test]
fn shared_named_tuple_and_empty_groups_expand_as_ordinary_impls() {
    for source in [
        "#[group(name = items, item = &dyn Trait, count = COUNT)] struct Named { #[group(items)] a: A, #[group(items)] b: B }",
        "#[group(name = items, item = &'_ str, vis = pub(crate))] pub struct Tuple(#[group(items)] String, usize);",
        "#[group(name = items, item = &u8)] struct Empty {}",
        "#[group(name = items, item = &T)] struct Generic<T: ?Sized> { #[group(items)] tail: T }",
        "#[group(name = items, item = &[u8; N])] struct Array<const N: usize>(#[group(items)] [u8; N]);",
        "#[group(name = first, item = &u8)] #[group(name = second, item = &u8)] struct Many { #[group(first, second,)] a: u8 }",
    ] {
        syn::parse2::<syn::ItemImpl>(expansion(source).unwrap()).unwrap();
    }
}

#[test]
fn group_declarations_diagnose_missing_and_duplicate_options() {
    for (source, message) in [
        ("struct Missing {}", "needs at least one"),
        (
            "#[group(item = &u8)] struct Missing {}",
            "requires `name = method`",
        ),
        (
            "#[group(name = items)] struct Missing {}",
            "requires `item = &Type`",
        ),
        (
            "#[group(name = a, name = b, item = &u8)] struct Duplicate {}",
            "duplicate group `name`",
        ),
        (
            "#[group(name = a, item = &u8, item = &u8)] struct Duplicate {}",
            "duplicate group `item`",
        ),
        (
            "#[group(name = a, item = &u8, count = A, count = B)] struct Duplicate {}",
            "duplicate group `count`",
        ),
        (
            "#[group(name = a, item = &u8, vis = pub, vis = pub)] struct Duplicate {}",
            "duplicate group `vis`",
        ),
        (
            "#[group(name = a, item = &u8, vis =)] struct Missing {}",
            "requires a Rust visibility",
        ),
        (
            "#[group(name = a, item = &u8, unknown)] struct Unknown {}",
            "unknown group option",
        ),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn only_shared_receiver_borrows_are_accepted_as_group_items() {
    for (item, message) in [
        ("u8", "shared reference"),
        ("Box<u8>", "shared reference"),
        ("&mut u8", "mutable groups are not supported"),
        ("&'static u8", "outer lifetime must be elided or '_"),
        ("&'a u8", "outer lifetime must be elided or '_"),
    ] {
        let source = format!("#[group(name = items, item = {item})] struct Value {{}}");
        let error = expansion(&source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn generated_method_and_count_names_share_one_collision_domain() {
    for source in [
        "#[group(name = items, item = &u8, count = items)] struct Value {}",
        "#[group(name = items, item = &u8)] #[group(name = items, item = &u8)] struct Value {}",
        "#[group(name = a, item = &u8, count = COUNT)] #[group(name = b, item = &u8, count = COUNT)] struct Value {}",
        "#[group(name = r#type, item = &u8)] #[group(name = r#type, item = &u8)] struct Value {}",
    ] {
        assert!(expansion(source).unwrap_err().to_string().contains("would generate"));
    }
}

#[test]
fn field_membership_is_explicit_and_unique() {
    for (field, message) in [
        (
            "#[group(missing)] value: u8",
            "unknown FieldGroup `missing`",
        ),
        ("#[group(items, items)] value: u8", "duplicate membership"),
        (
            "#[group(items)] #[group(items)] value: u8",
            "duplicate membership",
        ),
        (
            "#[group()] value: u8",
            "requires at least one declared group name",
        ),
        ("#[group(name = items)] value: u8", "expected `,`"),
    ] {
        let source = format!("#[group(name = items, item = &u8)] struct Value {{ {field} }}");
        let error = expansion(&source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn raw_engines_retain_shape_and_conditional_guards() {
    for (source, message) in [
        (
            "#[group(name = a, item = &u8)] enum Value { A }",
            "named and tuple structs",
        ),
        (
            "#[group(name = a, item = &u8)] struct Value;",
            "named and tuple structs",
        ),
        (
            "#[repr(C, packed(2))] #[group(name = a, item = &u8)] struct Value { value: u8 }",
            "packed",
        ),
        (
            "#[group(name = a, item = &u8)] struct Value { #[cfg(any())] value: u8 }",
            "remaining conditional",
        ),
        (
            "#[group(name = a, item = &u8)] struct Value<#[cfg(all())] T>(T);",
            "remaining conditional",
        ),
        (
            "#[group(name = a, item = &u8)] struct Value<#[group(a)] T>(T);",
            "not generic parameters",
        ),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}
