use super::{generated, methods, quote};
use quote::ToTokens;

#[test]
fn unchecked_and_checked_groups_have_distinct_application_boundaries() {
    let unchecked = generated(quote! {
        struct Options { #[patch] value: u8 }
    });
    let names = methods(&unchecked, "OptionsPatch")
        .iter()
        .map(|method| method.sig.ident.to_string())
        .collect::<Vec<_>>();
    assert!(names.iter().any(|name| name == "apply"));
    assert!(!names.iter().any(|name| name == "try_apply"));
    assert!(!unchecked
        .to_token_stream()
        .to_string()
        .contains("OptionsPatchError"));

    let checked = generated(quote! {
        #[patch(validate = Self::validate, error = Error)]
        struct Options { #[patch] value: u8 }
    });
    let names = methods(&checked, "OptionsPatch")
        .iter()
        .map(|method| method.sig.ident.to_string())
        .collect::<Vec<_>>();
    assert!(!names.iter().any(|name| name == "apply"));
    assert!(names.iter().any(|name| name == "try_apply"));
    let recover = methods(&checked, "OptionsPatchError")
        .iter()
        .map(|method| method.sig.ident.to_string())
        .collect::<Vec<_>>();
    assert_eq!(recover, ["original", "patch", "error", "into_parts"]);
}

#[test]
fn selected_storage_preserves_the_whole_optional_field() {
    let file = generated(quote! {
        struct Options {
            #[patch] value: Option<Option<u8>>,
            retained: String,
        }
    });
    let patch = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) if item.ident == "OptionsPatch" => Some(item),
            _ => None,
        })
        .unwrap();
    assert_eq!(patch.fields.len(), 2);
    assert_eq!(
        patch
            .fields
            .iter()
            .next()
            .unwrap()
            .ty
            .to_token_stream()
            .to_string(),
        ":: core :: option :: Option < Option < Option < u8 > > >"
    );
    assert!(methods(&file, "OptionsPatch")
        .iter()
        .all(|method| method.sig.ident != "retained"));
}

#[test]
fn owner_self_is_normalized_in_types_bounds_error_and_validator() {
    let file = generated(quote! {
        #[patch(validate = Self::validate, error = <Self as Policy>::Error)]
        struct Node<T>
        where
            Self: Policy,
        {
            #[patch] next: Option<Box<Self>>,
            retained: T,
        }
    });
    let text = file.to_token_stream().to_string();
    assert!(text.contains("Box < Node :: < T > >"), "{text}");
    assert!(text.contains("Node :: < T > : Policy"), "{text}");
    assert!(
        text.contains("< Node :: < T > as Policy > :: Error"),
        "{text}"
    );
    assert!(text.contains("Node :: < T > :: validate"), "{text}");
}

#[test]
fn qualified_validator_paths_keep_owner_self_and_explicit_arguments() {
    let file = generated(quote! {
        #[patch(validate = <Self as Policy>::validate::<u8>, error = Error)]
        struct Options<T> {
            #[patch] value: T,
        }
    });
    let text = file.to_token_stream().to_string();
    assert!(
        text.contains("< Options :: < T > as Policy > :: validate :: < u8 >"),
        "{text}"
    );
}

#[test]
fn rejection_error_parameter_is_appended_without_invalid_defaults() {
    let file = generated(quote! {
        #[patch(validate = Self::validate, error = Error)]
        struct Options<T = u8, const N: usize = 4> {
            #[patch] value: T,
            retained: [u8; N],
        }
    });
    let structures = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Struct(item) => Some(item),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(structures.len(), 2);
    assert_eq!(structures[0].generics.params.len(), 2);
    assert_eq!(structures[1].generics.params.len(), 3);
    for parameter in &structures[1].generics.params {
        match parameter {
            syn::GenericParam::Type(parameter) => assert!(parameter.default.is_none()),
            syn::GenericParam::Const(parameter) => assert!(parameter.default.is_none()),
            _ => {}
        }
    }
    assert!(
        matches!(structures[0].generics.params.first(), Some(syn::GenericParam::Type(parameter)) if parameter.default.is_some())
    );
}

#[test]
fn generated_bindings_avoid_existing_const_and_error_parameter_names() {
    let file = generated(quote! {
        #[patch(validate = check, error = Error)]
        struct Options<__ErgonomicsPatchError, const __ergonomics_value: usize, const __ergonomics_owner: usize, const __ergonomics_error: usize> {
            #[patch] value: __ErgonomicsPatchError,
        }
    });
    let text = file.to_token_stream().to_string();
    for fresh in [
        "__ergonomics_value_0",
        "__ergonomics_owner_0",
        "__ergonomics_error_0",
        "__ErgonomicsPatchError_0",
    ] {
        assert!(text.contains(fresh), "{fresh}: {text}");
    }
}

#[test]
fn the_error_parameter_cannot_shadow_an_owner_or_explicit_patch_name() {
    for input in [
        quote! {
            #[patch(validate = check, error = Error)]
            struct __ErgonomicsPatchError { #[patch] value: u8 }
        },
        quote! {
            #[patch(name = __ErgonomicsPatchError, validate = check, error = Error)]
            struct Owner { #[patch] value: u8 }
        },
    ] {
        let file = generated(input);
        let error = file
            .items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Struct(item) => Some(item),
                _ => None,
            })
            .nth(1)
            .unwrap();
        let Some(syn::GenericParam::Type(parameter)) = error.generics.params.last() else {
            panic!("the rejection has a type parameter for its error");
        };
        assert_eq!(parameter.ident, "__ErgonomicsPatchError_0");
    }
}

#[test]
fn default_and_marker_add_no_value_default_clone_or_owner_auto_trait_requirement() {
    let file = generated(quote! {
        struct Options<T: ?Sized> {
            #[patch] value: Box<T>,
        }
    });
    let text = file.to_token_stream().to_string();
    assert!(
        text.contains("PhantomData < fn () -> * const Options < T > >"),
        "{text}"
    );
    assert!(!text.contains("T : :: core :: default :: Default"));
    assert!(!text.contains("Clone"));
    let patch = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) => Some(item),
            _ => None,
        })
        .unwrap();
    let predicates = patch
        .generics
        .where_clause
        .as_ref()
        .unwrap()
        .to_token_stream()
        .to_string();
    assert!(
        !predicates.contains("Options < T > : :: core :: marker :: Sized"),
        "{predicates}"
    );
    let apply = methods(&file, "OptionsPatch")
        .into_iter()
        .find(|method| method.sig.ident == "apply")
        .unwrap();
    assert!(apply.sig.generics.where_clause.is_some());
}

#[test]
fn error_traits_only_bound_the_fresh_error_parameter() {
    let file = generated(quote! {
        #[patch(validate = check, error = NotDebug)]
        struct Options { #[patch] value: String }
    });
    let text = file.to_token_stream().to_string();
    assert!(text.contains("__ErgonomicsPatchError : :: core :: fmt :: Debug"));
    assert!(text.contains("__ErgonomicsPatchError : :: core :: fmt :: Display"));
    assert!(text.contains("__ErgonomicsPatchError : :: core :: error :: Error + 'static"));
    assert!(!text.contains("NotDebug : :: core :: fmt :: Debug"));
    assert!(!text.contains("Options : :: core :: fmt :: Debug"));
}

#[test]
fn emission_adds_no_lint_suppression_or_facade_runtime_path() {
    let file = generated(quote! {
        #[patch(validate = check, error = Error)]
        struct Options { #[doc = "Selected input."] #[patch(into)] value: String }
    });
    let text = file.to_token_stream().to_string();
    assert!(text.contains("Selected input."));
    assert!(!text.contains("allow ("));
    assert!(!text.contains(":: ergonomics ::"));
}
