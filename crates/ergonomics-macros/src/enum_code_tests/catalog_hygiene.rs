use super::catalog_support::{constant, method};
use super::{generated, quote, ToTokens};

#[test]
fn reverse_lookup_binding_is_fresh_against_owner_const_parameters_and_variants() {
    let file = generated(quote! {
        #[code(catalog)]
        enum __ergonomics_code_index<const __ergonomics_code_index_0: usize> {
            #[code("first")] __ergonomics_code_index_1,
            #[code("raw")] r#type,
        }
    });
    let lookup = method(&file, "from_index");
    assert_eq!(
        lookup.sig.inputs.to_token_stream().to_string(),
        "__ergonomics_code_index_2 : :: core :: primitive :: usize ,"
    );
    assert!(lookup
        .block
        .to_token_stream()
        .to_string()
        .contains("match __ergonomics_code_index_2"));
    assert!(lookup
        .block
        .to_token_stream()
        .to_string()
        .contains("Self :: r#type"));
}

#[test]
fn all_catalog_primitive_and_option_names_are_fully_qualified() {
    let file = generated(quote! {
        #[code(catalog)] enum Mode {
            #[code("some")] Some,
            #[code("none")] None,
            #[code("usize")] usize,
        }
    });
    assert_eq!(
        constant(&file, "COUNT").ty.to_token_stream().to_string(),
        ":: core :: primitive :: usize"
    );
    let lookup = method(&file, "from_index").to_token_stream().to_string();
    assert!(lookup.contains(":: core :: primitive :: usize"));
    assert!(lookup.contains(":: core :: option :: Option < Self >"));
    assert!(lookup.contains(":: core :: option :: Option :: Some (Self :: Some)"));
    assert!(lookup.contains(":: core :: option :: Option :: Some (Self :: None)"));
    assert!(lookup.contains(":: core :: option :: Option :: None"));
}

#[test]
fn catalog_owner_named_like_a_generated_item_still_uses_qualified_self_variants() {
    let file = generated(quote! {
        #[code(catalog)] enum COUNT<const ALL: usize> {
            #[code("ready")] Ready,
        }
    });
    assert_eq!(
        constant(&file, "ALL").expr.to_token_stream().to_string(),
        "[Self :: Ready]"
    );
    assert_eq!(
        constant(&file, "ALL").ty.to_token_stream().to_string(),
        "[Self ; 1usize]"
    );
    assert!(method(&file, "from_index")
        .block
        .to_token_stream()
        .to_string()
        .contains("Self :: Ready"));
}
