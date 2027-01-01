use super::{generated, methods, quote};
use quote::ToTokens;

fn lookup(file: &syn::File, name: &str) -> syn::ImplItemFn {
    methods(file, name)
        .into_iter()
        .find(|method| method.sig.ident == "try_from_lookup")
        .unwrap()
        .clone()
}

#[test]
fn lookup_parameters_and_source_bounds_are_method_local() {
    let file = generated(quote! {
        #[patch(lookup(error = Error))]
        struct Options<T: ?Sized> {
            retained: *const T,
            #[patch(key = "A", parse = read)] value: u8,
        }
    });
    let method = lookup(&file, "OptionsPatch");
    assert!(method.sig.receiver().is_none());
    assert_eq!(method.sig.generics.params.len(), 2);
    let method_bounds = method
        .sig
        .generics
        .where_clause
        .unwrap()
        .to_token_stream()
        .to_string();
    assert!(method_bounds.contains("AsRef < :: core :: primitive :: str >"));
    assert!(method_bounds.contains("FnMut (& 'static :: core :: primitive :: str)"));
    assert!(method_bounds.contains("Option < __ErgonomicsLookupValue > , Error"));
    for item in &file.items {
        if let syn::Item::Struct(item) = item {
            let bounds = item.generics.to_token_stream().to_string();
            assert!(!bounds.contains("AsRef"));
            assert!(!bounds.contains("__ErgonomicsLookup"));
            assert!(!bounds.contains("Clone"));
            assert!(!bounds.contains("Default"));
        }
    }
}

#[test]
fn parser_result_is_the_exact_whole_field_and_lookup_error_type() {
    let file = generated(quote! {
        #[patch(lookup(error = ReadError))]
        struct Options {
            #[patch(into, key = "A", parse = read)] value: Option<Option<String>>,
        }
    });
    let text = lookup(&file, "OptionsPatch").to_token_stream().to_string();
    assert!(
        text.contains("Result < Option < Option < String > > , ReadError >"),
        "{text}"
    );
    assert!(
        text.contains("AsRef :: < :: core :: primitive :: str > :: as_ref"),
        "{text}"
    );
    assert!(!text.contains("Into"));
    assert!(!text.contains("From"));
    assert!(!text.contains("clone"));
    assert!(!text.contains("default"));
}

#[test]
fn emitted_reads_preserve_field_order_and_only_selected_mappings() {
    let file = generated(quote! {
        #[patch(lookup(error = Error))]
        struct Options {
            #[patch(key = "Z", parse = first)] first: u8,
            #[patch] manual: u8,
            #[patch(key = "A", parse = second)] second: u8,
            retained: u8,
        }
    });
    let text = lookup(&file, "OptionsPatch").to_token_stream().to_string();
    assert_eq!(text.matches("\"Z\"").count(), 2);
    assert_eq!(text.matches("\"A\"").count(), 2);
    assert!(text.rfind("\"Z\"").unwrap() < text.find("\"A\"").unwrap());
    assert!(text.contains("__ergonomics_field_0"));
    assert!(!text.contains("__ergonomics_field_1"));
    assert!(text.contains("__ergonomics_field_2"));
    assert!(!text.contains("retained"));
}

#[test]
fn owner_self_paths_in_parser_and_lookup_error_keep_the_owner() {
    let file = generated(quote! {
        #[patch(lookup(error = <Self as Policy>::Error))]
        struct Options<T> {
            #[patch(key = "A", parse = <Self as Policy>::read::<Self>)] value: T,
        }
    });
    let text = lookup(&file, "OptionsPatch").to_token_stream().to_string();
    assert!(
        text.contains("< Options :: < T > as Policy > :: Error"),
        "{text}"
    );
    assert!(
        text.contains("< Options :: < T > as Policy > :: read :: < Options :: < T > >"),
        "{text}"
    );
}

#[test]
fn renamed_companion_and_native_visibility_apply_to_lookup() {
    let file = generated(quote! {
        #[patch(name = Update, lookup(error = ReadError))]
        pub(in crate::settings) struct Options {
            #[patch(key = "A", parse = read)] value: u8,
        }
    });
    let method = lookup(&file, "Update");
    assert_eq!(
        method.vis.to_token_stream().to_string(),
        "pub (in crate :: settings)"
    );
}

#[test]
fn generated_method_names_avoid_existing_type_and_const_parameters() {
    let file = generated(quote! {
        #[patch(lookup(error = Error))]
        struct Options<__ErgonomicsLookupValue, __ErgonomicsLookup,
            const __ergonomics_lookup: usize, const __ergonomics_patch: usize,
            const __ergonomics_input: usize, const __ergonomics_result: usize> {
            #[patch(key = "A", parse = read)] value: u8,
        }
    });
    let text = lookup(&file, "OptionsPatch").to_token_stream().to_string();
    for expected in [
        "__ErgonomicsLookupValue_0",
        "__ErgonomicsLookup_0",
        "__ergonomics_lookup_0",
        "__ergonomics_patch_0",
        "__ergonomics_input_0",
        "__ergonomics_result_0",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

#[test]
fn method_parameters_cannot_shadow_an_owner_or_companion_name() {
    for (input, name) in [
        (
            quote! {
                #[patch(lookup(error = Error))]
                struct __ErgonomicsLookupValue { #[patch(key = "A", parse = read)] value: u8 }
            },
            "__ErgonomicsLookupValuePatch",
        ),
        (
            quote! {
                #[patch(name = __ErgonomicsLookup, lookup(error = Error))]
                struct Owner { #[patch(key = "A", parse = read)] value: u8 }
            },
            "__ErgonomicsLookup",
        ),
    ] {
        let file = generated(input);
        let method = lookup(&file, name);
        assert!(method
            .sig
            .generics
            .to_token_stream()
            .to_string()
            .contains("_0"));
    }
}
