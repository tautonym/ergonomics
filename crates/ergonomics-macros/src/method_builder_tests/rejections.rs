use super::*;

#[test]
fn rejects_elided_stored_borrows() {
    assert!(
        rejection(quote! { impl Worker { #[builder] fn read(&self, value: &str) {} } })
            .contains("inputs require explicit named lifetimes")
    );
}

#[test]
fn rejects_anonymous_owner_lifetimes() {
    assert!(
        rejection(quote! { impl Worker<'_> { #[builder] fn read(&self) {} } })
            .contains("owners require explicit named lifetimes")
    );
}

#[test]
fn rejects_consuming_output_elision() {
    assert!(rejection(
        quote! { impl Worker { #[builder] fn read<'a>(self, value: &'a str) -> &str { value } } }
    )
    .contains("consuming method builder outputs require explicit named lifetimes"));
}

#[test]
fn rejects_type_macros_and_precise_capture() {
    for item in [
        quote! { impl Worker { #[builder] fn read(&self, value: Input!()) {} } },
        quote! { impl Worker { #[builder] fn read(&self) -> impl Copy + use<> { 1 } } },
    ] {
        assert!(!rejection(item).is_empty());
    }
}

#[test]
fn rejects_typed_receivers() {
    assert!(
        rejection(quote! { impl Worker { #[builder] fn read(self: Box<Self>) {} } })
            .contains("typed receivers and Pin projection are unsupported")
    );
}

#[test]
fn rejects_unsafe_const_and_foreign_methods() {
    for method in [
        quote!(
            unsafe fn read(&self) {}
        ),
        quote!(
            const fn read(&self) {}
        ),
        quote!(
            extern "C" fn read(&self) {}
        ),
    ] {
        assert!(rejection(quote!(impl Worker { #[builder] #method }))
            .contains("safe, non-const Rust methods"));
    }
}

#[test]
fn rejects_receiver_defaults_in_expressions_or_macro_input() {
    for value in [
        quote!(self.limit),
        quote!(choose!(self)),
        quote!(Wrapper::<{ self.limit }>::VALUE),
    ] {
        assert!(rejection(quote! { impl Worker { #[builder] fn read(&self, #[builder(default = #value)] limit: usize) {} } })
            .contains("defaults cannot access self"));
    }
}

#[test]
fn rejects_generated_entry_collisions() {
    assert!(rejection(quote! {
        impl Worker { #[builder] fn read(&self) {} fn read_builder(&self) {} }
    })
    .contains("entry `read_builder` conflicts"));
}

#[test]
fn rejects_generated_type_collisions() {
    assert!(rejection(quote! {
        impl Worker { #[builder] fn read_value(&self) {} #[builder] fn readValue(&self) {} }
    })
    .contains("type `WorkerReadValueBuilder` conflicts"));
}

#[test]
fn rejects_method_marker_options_and_duplicate_markers() {
    assert!(
        rejection(quote! { impl Worker { #[builder(default)] fn read(&self) {} } })
            .contains("mark a method with bare #[builder]")
    );
    assert!(
        rejection(quote! { impl Worker { #[builder] #[builder] fn read(&self) {} } })
            .contains("only once")
    );
}

#[test]
fn rejects_unselected_parameter_helpers() {
    assert!(rejection(quote! {
        impl Worker {
            #[builder] fn read(&self) {}
            fn write(&self, #[builder(default)] limit: usize) {}
        }
    })
    .contains("require a method or constructor marked #[builder]"));
}

#[test]
fn rejects_trait_impls_and_generic_name_collisions() {
    assert!(
        rejection(quote! { impl Read for Worker { #[builder] fn read(&self) {} } })
            .contains("inherent impl, not a trait impl")
    );
    assert!(
        rejection(quote! { impl Worker { #[builder] fn read<WorkerReadBuilder>(&self) {} } })
            .contains("generic parameter conflicts")
    );
}
