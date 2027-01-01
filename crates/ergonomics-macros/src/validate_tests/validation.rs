use super::*;

#[test]
fn rejects_non_struct_and_packed_shapes() {
    rejects(
        quote!(
            #[validate(error = E, check(test))]
            enum Record {
                Item,
            }
        ),
        "supports structs",
    );
    rejects(
        quote!(#[validate(error = E, check(test))] union Record { item: u8 }),
        "supports structs",
    );
    rejects(
        quote!(
            #[repr(packed)]
            #[validate(error = E, check(test))]
            struct Record(u8);
        ),
        "does not support #[repr(packed)]",
    );
}

#[test]
fn rejects_remaining_conditionals_in_each_scope() {
    for declaration in [
        quote!(
            #[cfg(all())]
            #[validate(error = E, check(check))]
            struct Record;
        ),
        quote!(
            #[cfg_attr(all(), allow(dead_code))]
            #[validate(error = E, check(check))]
            struct Record;
        ),
        quote!(
            #[validate(error = E)]
            struct Record {
                #[cfg(all())]
                #[validate(check)]
                value: u8,
            }
        ),
        quote!(
            #[validate(error = E, check(check))]
            struct Record {
                #[cfg(all())]
                unselected: u8,
            }
        ),
        quote!(
            #[validate(error = E, check(check))]
            struct Record<#[cfg(all())] T>(T);
        ),
        quote!(
            #[validate(error = E, check(check))]
            struct Record<#[cfg_attr(all(), doc = "x")] T>(T);
        ),
    ] {
        rejects(
            declaration,
            "does not support remaining conditional attributes",
        );
    }
}

#[test]
fn rejects_validation_helpers_on_generic_parameters() {
    for parameter in [
        quote!(
            #[validate(check)]
            T
        ),
        quote!(#[validate(check)] 'a),
        quote!(#[validate(check)] const N: usize),
    ] {
        rejects(
            quote!(#[validate(error = E, check(check))] struct Record<#parameter>;),
            "not generic parameters",
        );
    }
}

#[test]
fn aligned_c_layouts_and_selected_public_fields_are_allowed() {
    generated(quote! {
        #[repr(C, align(8))]
        #[validate(error = E)]
        pub struct Record { #[validate(check)] pub value: u8 }
    });
}
