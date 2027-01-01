use super::*;

#[test]
fn rejects_non_wrapper_shapes() {
    for item in [
        quote!(
            struct Name;
        ),
        quote!(
            struct Name();
        ),
        quote!(
            struct Name(String, String);
        ),
        quote!(
            struct Name {
                first: String,
                second: String,
            }
        ),
        quote!(
            enum Name {
                First,
            }
        ),
        quote!(union Name { field: u64 }),
    ] {
        rejects(
            quote!(#[validated(validate(check), error = E)] #item),
            "exactly one named or tuple field",
        );
    }
}

#[test]
fn rejects_any_explicit_field_visibility() {
    for visibility in [
        quote!(pub),
        quote!(pub(crate)),
        quote!(pub(super)),
        quote!(pub(self)),
    ] {
        rejects(
            quote!(#[validated(validate(check), error = E)] struct Name(#visibility String);),
            "private field with inherited visibility",
        );
    }
}

#[test]
fn rejects_packed_structs_with_or_without_alignment_argument() {
    for representation in [quote!(packed), quote!(C, packed(2))] {
        rejects(
            quote!(
                #[repr(#representation)]
                #[validated(validate(check), error = E)]
                struct Name(u64);
            ),
            "does not support #[repr(packed)]",
        );
    }
}

#[test]
fn rejects_helper_attributes_on_fields_and_generics() {
    for item in [
        quote!(
            struct Name(#[validated(into)] String);
        ),
        quote!(
            struct Name<#[validated(into)] T>(T);
        ),
        quote!(
            struct Name<#[validated(into)] 'a>(&'a str);
        ),
        quote!(
            struct Name<#[validated(into)] const N: usize>([u8; N]);
        ),
    ] {
        rejects(
            quote!(#[validated(validate(check), error = E)] #item),
            "on the wrapper struct, not on fields or generic parameters",
        );
    }
}

#[test]
fn rejects_remaining_conditionals_in_relocated_declarations() {
    for item in [
        quote!(
            #[cfg(enabled)]
            struct Name(String);
        ),
        quote!(
            struct Name(#[cfg(enabled)] String);
        ),
        quote!(
            struct Name<#[cfg_attr(enabled, some)] T>(T);
        ),
    ] {
        rejects(
            quote!(#[validated(validate(check), error = E)] #item),
            "remaining conditional attributes",
        );
    }
}

#[test]
fn rejects_opaque_macros_in_field_error_and_generic_types() {
    for item in [
        quote!(
            #[validated(validate(check), error = E)]
            struct Name(inner!());
        ),
        quote!(
            #[validated(validate(check), error = error!())]
            struct Name(String);
        ),
        quote!(
            #[validated(validate(check), error = E)]
            struct Name<T = default!()>(T);
        ),
    ] {
        rejects(item, "cannot relocate opaque macro input");
    }
}

#[test]
fn rejects_inferred_and_opaque_types() {
    for item in [
        quote!(
            #[validated(validate(check), error = _)]
            struct Name(String);
        ),
        quote!(
            #[validated(validate(check), error = E)]
            struct Name(_);
        ),
        quote!(
            #[validated(validate(check), error = E)]
            struct Name(impl Trait);
        ),
    ] {
        rejects(item, "requires explicit field, error, and generic types");
    }
}
