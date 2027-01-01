use super::{generated, inherent, quote, ToTokens};

#[test]
fn inherent_surface_has_owner_visibility_and_only_one_const_method() {
    let file = generated(quote! {
        pub(crate) enum State { #[code("ready")] Ready }
    });
    let item = inherent(&file);
    let mut methods = Vec::new();
    let mut constants = Vec::new();
    for member in &item.items {
        match member {
            syn::ImplItem::Fn(method) => {
                methods.push((method.sig.ident.to_string(), method.sig.constness.is_some()));
                assert_eq!(method.vis.to_token_stream().to_string(), "pub (crate)");
            }
            syn::ImplItem::Const(constant) => {
                constants.push(constant.ident.to_string());
                assert_eq!(constant.vis.to_token_stream().to_string(), "pub (crate)");
            }
            _ => panic!("unexpected inherent member"),
        }
    }
    assert_eq!(
        methods,
        [
            ("as_str".to_owned(), true),
            ("parse_code".to_owned(), false)
        ]
    );
    assert_eq!(constants, ["CODES"]);
    assert!(item.generics.params.is_empty());
    assert!(item.generics.where_clause.is_none());
}

#[test]
fn canonical_catalog_excludes_aliases_and_preserves_declaration_order() {
    let file = generated(quote! {
        enum State {
            #[code("z", alias = "old-z")] First,
            #[code("a", alias = "old-a")] Second,
        }
    });
    let catalog = inherent(&file)
        .items
        .iter()
        .find_map(|member| match member {
            syn::ImplItem::Const(item) => Some(item),
            _ => None,
        })
        .expect("catalog constant");
    assert_eq!(
        catalog.expr.to_token_stream().to_string(),
        "& [\"z\" , \"a\"]"
    );
    assert_eq!(
        catalog.ty.to_token_stream().to_string(),
        "& 'static [& 'static :: core :: primitive :: str]"
    );
}

#[test]
fn aliases_share_the_canonical_variants_match_arm() {
    let file = generated(quote! {
        enum State { #[code("ready", alias = "open", alias = "1")] Ready }
    });
    let lookup = inherent(&file)
        .items
        .iter()
        .find_map(|member| match member {
            syn::ImplItem::Fn(method) if method.sig.ident == "parse_code" => Some(method),
            _ => None,
        })
        .expect("lookup method");
    let syn::Stmt::Expr(syn::Expr::Match(expression), _) = &lookup.block.stmts[0] else {
        panic!("a direct exact match");
    };
    assert_eq!(expression.arms.len(), 2);
    assert_eq!(
        expression.arms[0].pat.to_token_stream().to_string(),
        "\"ready\" | \"open\" | \"1\""
    );
    assert!(matches!(expression.arms[1].pat, syn::Pat::Wild(_)));
    assert_eq!(
        expression.arms[1].body.to_token_stream().to_string(),
        ":: core :: option :: Option :: None"
    );
}

#[test]
fn display_uses_standard_padding_and_never_exposes_aliases() {
    let file = generated(quote! {
        #[code(display)] enum State { #[code("ready", alias = "open")] Ready }
    });
    let output = file.to_token_stream().to_string();
    assert!(output.contains(":: core :: fmt :: Formatter :: pad"));
    assert!(output.contains("Self :: as_str (self)"));
    assert!(!output.contains("from_str"));
    assert!(!output.contains("ParseError"));
}

#[test]
fn error_companion_is_nameable_unit_type_without_owner_generics() {
    let file = generated(quote! {
        #[code(from_str)] pub enum State<const N: usize = 2> { #[code("ready")] Ready }
    });
    let companion = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) => Some(item),
            _ => None,
        })
        .expect("named parse error");
    assert_eq!(companion.ident, "StateParseError");
    assert!(matches!(companion.fields, syn::Fields::Unit));
    assert!(companion.generics.params.is_empty());
    assert!(matches!(companion.vis, syn::Visibility::Public(_)));
    let output = file.to_token_stream().to_string();
    assert!(output.contains("unknown code for State"));
    assert!(output.contains("Result :: Err (StateParseError { })"));
    assert!(!output.contains("Copy"));
    assert!(!output.contains("Clone"));
    assert!(!output.contains("Default"));
}

#[test]
fn original_generics_and_where_clauses_are_preserved_without_extra_bounds() {
    let file = generated(quote! {
        enum State<const N: usize = 2> where [u8; N]: Sized {
            #[code("ready")] Ready,
        }
    });
    let item = inherent(&file);
    let syn::GenericParam::Const(parameter) = &item.generics.params[0] else {
        panic!("const generic");
    };
    assert_eq!(parameter.ident, "N");
    assert!(parameter.default.is_none());
    assert_eq!(
        item.self_ty.to_token_stream().to_string(),
        "State < { N } >"
    );
    assert_eq!(
        item.generics.where_clause.to_token_stream().to_string(),
        "where [u8 ; N] : Sized"
    );
}

#[test]
fn method_bindings_are_fresh_against_const_parameters_and_variants() {
    let file = generated(quote! {
        #[code(display, from_str)]
        enum State<const __ergonomics_code_input: usize, const __ergonomics_code_formatter: usize> {
            #[code("ready")] __ergonomics_code_value,
        }
    });
    let output = file.to_token_stream().to_string();
    assert!(output
        .contains("fn parse_code (__ergonomics_code_input_0 : & :: core :: primitive :: str)"));
    assert!(output.contains("__ergonomics_code_formatter_0 : & mut"));
    assert!(output.contains("Option :: Some (__ergonomics_code_value_0)"));
}

#[test]
fn raw_variants_and_unit_discriminants_do_not_determine_codes() {
    let file = generated(quote! {
        #[repr(u8)] enum State {
            #[code("type-name")] r#type = 10,
            #[code("other")] Other = 2,
        }
    });
    let output = file.to_token_stream().to_string();
    assert!(output.contains("Self :: r#type => \"type-name\""));
    assert!(!output.contains("10"));
    assert!(!output.contains("repr"));
}

#[test]
fn primitive_strings_and_the_parsing_error_use_unambiguous_paths() {
    let file = generated(quote! {
        #[code(from_str)] enum State { #[code("error")] Err }
    });
    let output = file.to_token_stream().to_string();
    assert_eq!(output.matches(":: core :: primitive :: str").count(), 4);
    assert!(!output.contains("& str"));
    assert!(!output.contains("& 'static str"));
    assert!(output.contains("< Self as :: core :: str :: FromStr > :: Err"));
}

#[test]
fn every_owner_impl_braces_const_arguments_that_share_the_error_type_name() {
    let file = generated(quote! {
        #[code(display, from_str)]
        enum Kind<const KindParseError: usize = 3> { #[code("ready")] Ready }
    });
    let mut owner_impls = 0;
    for item in &file.items {
        let syn::Item::Impl(item) = item else {
            continue;
        };
        if !item.generics.params.is_empty() {
            assert_eq!(
                item.self_ty.to_token_stream().to_string(),
                "Kind < { KindParseError } >",
            );
            owner_impls += 1;
        }
    }
    assert_eq!(owner_impls, 3);
}
