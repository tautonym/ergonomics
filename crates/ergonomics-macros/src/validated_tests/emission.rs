use super::*;

#[test]
fn pipeline_normalizes_before_validation_regardless_of_option_order() {
    let file = generated(quote! {
        #[validated(validate(check_a, check_b), error = E, normalize(trim, lower), into)]
        pub struct Name(String);
    });
    let body = constructor(&file).block.to_token_stream().to_string();
    let stages = [
        "Into :: into",
        "(trim)",
        "(lower)",
        "(check_a)",
        "(check_b)",
    ];
    let offsets = stages.map(|stage| body.find(stage).expect("selected stage"));
    assert!(offsets.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(body.rfind("Self").expect("construction") > offsets[4]);
}

#[test]
fn exact_input_is_default_and_into_is_selected_explicitly() {
    let exact = generated(quote! {
        #[validated(validate(check), error = E)] struct Name(String);
    });
    let converting = generated(quote! {
        #[validated(validate(check), error = E, into)] struct Name(String);
    });
    assert!(!constructor(&exact)
        .sig
        .to_token_stream()
        .to_string()
        .contains("Into"));
    assert!(constructor(&converting)
        .sig
        .to_token_stream()
        .to_string()
        .contains("Into"));
}

#[test]
fn companion_preserves_defaults_and_appends_defaulted_error_parameter() {
    let file = generated(quote! {
        #[validated(validate(check), error = Failure<T>)]
        pub struct Name<'a, T = String, const N: usize = 4>(&'a [T; N]);
    });
    let companion = companion(&file);
    assert_eq!(companion.ident, "NameRejection");
    assert_eq!(companion.generics.params.len(), 4);
    let parameters = companion.generics.to_token_stream().to_string();
    assert!(parameters.contains("T = String"));
    assert!(parameters.contains("N : usize = 4"));
    assert!(parameters.contains("= Failure < T >"));
    assert!(constructor(&file)
        .sig
        .to_token_stream()
        .to_string()
        .contains("{ N }"));
}

#[test]
fn companion_self_names_the_owner_in_fields_errors_and_bounds() {
    let file = generated(quote! {
        #[validated(validate(Self::check), error = <Self as Domain>::Error)]
        struct Name<T>(<Self as Domain>::Value) where Self: Domain<T>;
    });
    let rejection = companion(&file).to_token_stream().to_string();
    assert!(!rejection.contains("Self"));
    assert!(rejection.contains("Name :: < T >"));
    assert!(constructor(&file)
        .block
        .to_token_stream()
        .to_string()
        .contains("Self :: check"));
}

#[test]
fn only_rejection_receives_formatting_traits() {
    let file = generated(quote! {
        #[validated(validate(check), error = E)] struct Name(String);
    });
    let traits = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(item) => item.trait_.as_ref().map(|(_, path, _)| {
                (
                    path.segments.last().expect("trait").ident.to_string(),
                    item.self_ty.to_token_stream().to_string(),
                )
            }),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        traits
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        ["Debug", "Display", "Error"]
    );
    assert!(traits
        .iter()
        .all(|(_, target)| target.starts_with("NameRejection")));
    let all = file.to_token_stream().to_string();
    for absent in ["unsafe", "allow", "Clone", "Default", "FromStr", "AsMut"] {
        assert!(
            !all.contains(absent),
            "unexpected generated policy: {absent}"
        );
    }
}

#[test]
fn rejection_fields_and_accessors_preserve_visibility_and_order() {
    let file = generated(quote! {
        #[validated(validate(check), error = E)] pub(crate) struct Name { value: String }
    });
    assert!(matches!(
        companion(&file).vis,
        syn::Visibility::Restricted(_)
    ));
    assert!(companion(&file)
        .fields
        .iter()
        .all(|field| matches!(field.vis, syn::Visibility::Inherited)));
    let companion_impl = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Impl(item)
                if item.trait_.is_none()
                    && item
                        .self_ty
                        .to_token_stream()
                        .to_string()
                        .starts_with("NameRejection") =>
            {
                Some(item)
            }
            _ => None,
        })
        .expect("recovery methods");
    let names = companion_impl
        .items
        .iter()
        .filter_map(|item| match item {
            syn::ImplItem::Fn(item) => Some(item.sig.ident.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(names, ["value", "error", "into_parts"]);
    assert!(constructor(&file)
        .block
        .to_token_stream()
        .to_string()
        .contains("Self { value :"));
}

#[test]
fn generated_names_avoid_declared_type_const_and_function_names() {
    let file = generated(quote! {
        #[validated(validate(__ergonomics_failure0), error = __ErgonomicsValidationError0)]
        struct Name<__ErgonomicsValidationError0, const __ergonomics_value0: usize>(
            [__ErgonomicsValidationError0; __ergonomics_value0]
        );
    });
    let text = file.to_token_stream().to_string();
    assert!(text.contains("__ErgonomicsValidationError1"));
    assert!(text.contains("__ergonomics_value1"));
    assert!(text.contains("__ergonomics_failure1"));
}

#[test]
fn raw_owner_name_has_an_ordinary_companion_name() {
    let file = generated(quote! {
        #[validated(validate(check), error = E)] struct r#type(String);
    });
    assert_eq!(companion(&file).ident, "typeRejection");
}
