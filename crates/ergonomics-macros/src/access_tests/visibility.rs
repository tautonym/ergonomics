use super::expansion;
use super::support::{implementation, methods};
use quote::ToTokens;

#[test]
fn accessors_accept_native_rust_visibility_tokens() {
    for visibility in [
        "pub",
        "pub(crate)",
        "pub(super)",
        "pub(self)",
        "pub(in crate::outer)",
        "pub(in super::outer)",
        "pub(in self::inner)",
    ] {
        for helper in ["get", "into"] {
            let source =
                format!("pub struct Value {{ #[{helper}(vis = {visibility})] value: String }}");
            let item = implementation(&source);
            let expected: syn::Visibility = syn::parse_str(visibility).unwrap();
            assert_eq!(
                methods(&item)[0].vis.to_token_stream().to_string(),
                expected.to_token_stream().to_string()
            );
        }
    }
}

#[test]
fn omitted_visibility_inherits_the_owner_and_overrides_stay_independent() {
    for owner in ["pub", "pub(crate)", ""] {
        let item = implementation(&format!(
            "{owner} struct Value {{ #[get] #[into] pub value: u8 }}"
        ));
        let visibility: syn::Visibility = syn::parse_str(owner).unwrap();
        for method in methods(&item) {
            assert_eq!(
                method.vis.to_token_stream().to_string(),
                visibility.to_token_stream().to_string()
            );
        }
    }
    let item = implementation(
        "pub struct Value {
            #[get(option_ref, vis = pub(crate))]
            #[into(vis = pub(self))]
            value: Option<String>,
            #[get] #[into] other: u8,
        }",
    );
    let actual: Vec<_> = methods(&item)
        .into_iter()
        .map(|method| method.vis.to_token_stream().to_string())
        .collect();
    assert_eq!(actual, ["pub (crate)", "pub (self)", "pub", "pub"]);
}

#[test]
fn explicit_owner_visibility_leaves_existing_expansions_identical() {
    for options in [
        "name = r#match",
        "copy, const_fn, receiver = self",
        "clone",
        "deref",
        "option_ref",
        "option_deref",
    ] {
        let without = format!("pub struct Value {{ #[get({options})] value: Option<T> }}");
        let with = format!("pub struct Value {{ #[get({options}, vis = pub)] value: Option<T> }}");
        assert_eq!(
            expansion(&without).unwrap().to_string(),
            expansion(&with).unwrap().to_string()
        );
    }
    assert_eq!(
        expansion("pub struct Value { #[into] value: String }")
            .unwrap()
            .to_string(),
        expansion("pub struct Value { #[into(vis = pub)] value: String }")
            .unwrap()
            .to_string()
    );
}

#[test]
fn native_visibility_must_be_present_well_formed_and_unquoted() {
    for syntax in [
        "vis",
        "vis()",
        "vis =",
        "vis = , name = selected",
        "vis = \"pub\"",
        "vis = private",
        "vis = crate",
        "vis = pub()",
        "vis = pub(foo)",
        "vis = pub(in)",
        "vis = pub(in crate::)",
        "vis = pub(super::outer)",
        "vis = pub(crate) extra",
    ] {
        for helper in ["get", "into"] {
            let source = format!("struct Value {{ #[{helper}({syntax})] value: String }}");
            let error = expansion(&source).unwrap_err().to_string();
            let message = format!("{helper} `vis` requires Rust visibility syntax");
            assert!(error.contains(&message), "{source}: {error}");
        }
    }
}

#[test]
fn duplicate_visibility_is_rejected_and_qualifier_order_is_irrelevant() {
    for helper in ["get", "into"] {
        let source =
            format!("struct Value {{ #[{helper}(vis = pub, vis = pub(crate))] value: String }}");
        let error = expansion(&source).unwrap_err().to_string();
        assert!(error.contains(&format!("duplicate {helper} `vis` option")));
    }
    let first = expansion(
        "struct Value { #[get(option_ref, vis = pub(crate), name = r#match)] value: Option<T> }",
    )
    .unwrap();
    let second = expansion(
        "struct Value { #[get(name = r#match, vis = pub(crate), option_ref)] value: Option<T> }",
    )
    .unwrap();
    assert_eq!(first.to_string(), second.to_string());
}
