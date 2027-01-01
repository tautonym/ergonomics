use super::expand;
use proc_macro2::TokenStream;
use quote::ToTokens;

fn expansion(source: &str) -> syn::Result<TokenStream> {
    expand(syn::parse_str(source).expect("valid Rust declaration"))
}

fn error(source: &str) -> String {
    expansion(source)
        .expect_err("unsupported declaration")
        .to_string()
}

#[test]
fn all_selected_operations_emit_parseable_impls() {
    for source in [
        "#[value(from)] struct Count(u64);",
        "#[value(as_ref)] struct Text(String);",
        "#[value(as_ref(deref), into_inner)] struct Text { text: String }",
        "#[value(try_from = Self::new, error = Invalid)] struct Checked(String);",
        "#[value(from_str = parse, error = Invalid)] struct Checked(String);",
        "#[value(try_from = Self::new, from_str = Self::parse, error = Invalid, as_ref, into_inner)] struct Checked(String);",
        "#[value(from, from_str = parse, error = (), as_ref, into_inner)] struct Parsed(u64);",
        "#[value(from, as_ref, into_inner,)] struct Value<'a, T: ?Sized, const N: usize>(&'a [T; N]) where T: Copy;",
        "#[value(try_from = <Self as Factory>::make, error = <Self as Factory>::Error)] struct Checked(Vec<u8>);",
    ] {
        syn::parse2::<syn::File>(expansion(source).unwrap()).unwrap();
    }
}

#[test]
fn selection_adds_only_the_requested_operations() {
    for (selection, expected) in [
        ("from", "From"),
        ("try_from = Self::new, error = Failure", "TryFrom"),
        ("from_str = Self::parse, error = Failure", "FromStr"),
        ("as_ref", "AsRef"),
        ("into_inner", "into_inner"),
    ] {
        let file: syn::File = syn::parse2(
            expansion(&format!("#[value({selection})] struct Value(String);")).unwrap(),
        )
        .unwrap();
        assert_eq!(file.items.len(), 1);
        assert!(file.items[0]
            .to_token_stream()
            .to_string()
            .contains(expected));
    }
}

#[test]
fn fallible_operations_call_the_chosen_function_without_reconstruction() {
    let expanded = expansion("#[value(try_from = Self::checked, from_str = custom::parse, error = Failure)] struct Value(String);").unwrap().to_string();
    assert!(expanded.contains("(Self :: checked) (__ergonomics_value0)"));
    assert!(expanded.contains("(custom :: parse) (__ergonomics_input0)"));
    assert!(!expanded.contains(":: into"));
    assert!(!expanded.contains(":: clone"));
    assert!(!expanded.contains("String ::"));
    assert!(!expanded.contains("Result :: Ok"));
    assert!(expanded.contains("type Error = Failure"));
    assert!(expanded.contains("type Err = Failure"));
}

#[test]
fn borrowing_and_extraction_have_independent_bounds() {
    let file: syn::File = syn::parse2(
        expansion("#[value(from, as_ref, into_inner)] struct Value<T: ?Sized>(T);").unwrap(),
    )
    .unwrap();
    let as_ref = &file.items[1];
    let syn::Item::Impl(as_ref) = as_ref else {
        panic!("AsRef impl")
    };
    assert!(as_ref.generics.where_clause.is_none());
    let syn::Item::Impl(inherent) = &file.items[2] else {
        panic!("inherent impl")
    };
    assert!(inherent.generics.where_clause.is_none());
    let syn::ImplItem::Fn(method) = &inherent.items[0] else {
        panic!("extraction method")
    };
    let predicates = &method
        .sig
        .generics
        .where_clause
        .as_ref()
        .unwrap()
        .predicates;
    assert_eq!(predicates.len(), 2);
    let predicates = predicates.to_token_stream().to_string();
    assert!(predicates.contains("Self : :: core :: marker :: Sized"));
    assert!(predicates.contains("T : :: core :: marker :: Sized"));
}

#[test]
fn deref_view_bounds_apply_to_the_actual_field_only() {
    let file: syn::File = syn::parse2(
        expansion("#[value(as_ref(deref), into_inner)] struct Value<T>(Pointer<T>);").unwrap(),
    )
    .unwrap();
    let syn::Item::Impl(as_ref) = &file.items[0] else {
        panic!("AsRef impl")
    };
    let predicates = &as_ref.generics.where_clause.as_ref().unwrap().predicates;
    assert_eq!(predicates.len(), 1);
    assert!(predicates
        .to_token_stream()
        .to_string()
        .contains("Pointer < T > : :: core :: ops :: Deref"));
    assert!(as_ref
        .to_token_stream()
        .to_string()
        .contains(":: Deref > :: deref (& self . 0)"));
    let syn::Item::Impl(inherent) = &file.items[1] else {
        panic!("inherent impl")
    };
    assert!(inherent.generics.where_clause.is_none());
}

#[test]
fn parsing_uses_its_own_input_borrow_without_inner_trait_bounds() {
    let file: syn::File = syn::parse2(
        expansion("#[value(from_str = Self::parse, error = ())] struct Value<'a, T>(&'a T);")
            .unwrap(),
    )
    .unwrap();
    let syn::Item::Impl(implementation) = &file.items[0] else {
        panic!("FromStr impl")
    };
    let predicates = &implementation
        .generics
        .where_clause
        .as_ref()
        .unwrap()
        .predicates;
    assert_eq!(predicates.len(), 2);
    let bounds = predicates.to_token_stream().to_string();
    assert!(bounds.contains("Self : :: core :: marker :: Sized"));
    assert!(bounds.contains("() : :: core :: marker :: Sized"));
    let rendered = implementation.to_token_stream().to_string();
    assert!(rendered.contains("fn from_str (__ergonomics_input0 : & :: core :: primitive :: str)"));
    assert!(!rendered.contains("T : :: core :: str :: FromStr"));
    assert!(!rendered.contains(":: error :: Error"));
    assert!(!rendered.contains(":: fmt :: Debug"));
}

#[test]
fn raw_names_generics_and_associated_types_remain_in_owner_scope() {
    let expanded = expansion("#[value(from, as_ref(deref), into_inner)] pub(crate) struct Value<'a, T: Trait, const N: usize> where T: 'a { r#type: <T as Trait>::Pointer<'a, N> }").unwrap().to_string();
    assert!(expanded.contains("Self { r#type :"));
    assert!(expanded.contains("& self . r#type"));
    assert!(expanded.contains("pub (crate) fn into_inner"));
    assert!(expanded.contains("T : 'a"));
    let associated = expansion("#[value(try_from = Self::new, from_str = <Self as Factory>::parse, error = <Self as Factory>::Failure)] struct Value<T>(<T as Source>::Inner);").unwrap().to_string();
    assert!(associated.contains("type Error = < Self as Factory > :: Failure"));
    assert!(associated.contains("type Err = < Self as Factory > :: Failure"));
    let recursive = expansion("#[value(as_ref, into_inner)] struct Value(Box<Self>);")
        .unwrap()
        .to_string();
    assert!(recursive.contains("AsRef < Box < Self > >"));
    assert!(recursive.contains("fn into_inner (self) -> Box < Self >"));
}

#[test]
fn generated_arguments_avoid_names_in_the_declaration() {
    let expanded = expansion("#[value(from, from_str = Self::parse, error = ())] struct Value<const __ergonomics_value0: usize, const __ergonomics_input0: usize>(u8);").unwrap().to_string();
    assert!(expanded.contains("fn from (__ergonomics_value1 : u8)"));
    assert!(expanded.contains("fn from_str (__ergonomics_input1 : & :: core :: primitive :: str)"));
}

#[test]
fn rejects_wrong_shapes_and_packed_or_conditional_fields() {
    for source in [
        "#[value(as_ref)] struct Unit;",
        "#[value(as_ref)] struct Empty();",
        "#[value(as_ref)] struct Empty {}",
        "#[value(as_ref)] struct Pair(u8, u8);",
        "#[value(as_ref)] struct Pair { a: u8, b: u8 }",
        "#[value(as_ref)] enum Enum { One(u8) }",
        "#[value(as_ref)] union Union { value: u8 }",
    ] {
        assert!(error(source).contains("exactly one named or tuple field"));
    }
    for repr in ["packed", "packed(2)", "C, packed"] {
        assert!(error(&format!(
            "#[repr({repr})] #[value(as_ref)] struct Value(u32);"
        ))
        .contains("#[repr(packed)]"));
    }
    assert!(error("#[value(as_ref)] struct Value(#[cfg(enabled)] u8);")
        .contains("remaining conditional attributes"));
}

#[test]
fn rejects_missing_duplicate_or_misplaced_attributes() {
    assert!(error("struct Value(u8);").contains("add #[value(...)]"));
    assert!(error("#[value] struct Value(u8);").contains("expected #[value(...)]"));
    assert!(error("#[value()] struct Value(u8);").contains("select at least one value operation"));
    assert!(error("#[value(from)] #[value(as_ref)] struct Value(u8);")
        .contains("use one #[value(...)]"));
    for source in [
        "#[value(from)] struct Value(#[value(as_ref)] u8);",
        "#[value(as_ref)] struct Value<#[value(from)] T>(T);",
        "enum Value { #[value(from)] One(u8) }",
    ] {
        assert!(error(source).contains("on the wrapper struct"));
    }
}

#[test]
fn rejects_conflicting_incomplete_and_unknown_options() {
    assert!(
        error("#[value(from, try_from = Self::new, error = Failure)] struct Value(u8);")
            .contains("from and try_from cannot be combined")
    );
    for selection in ["try_from = Self::new", "from_str = Self::parse"] {
        assert!(error(&format!("#[value({selection})] struct Value(u8);"))
            .contains("require error = Type"));
    }
    assert!(error("#[value(as_ref, error = Failure)] struct Value(u8);")
        .contains("error requires try_from or from_str"));
    assert!(error("#[value(clone)] struct Value(u8);").contains("unknown value option"));
    assert!(error("#[value(as_ref, as_ref)] struct Value(u8);")
        .contains("duplicate value `as_ref` option"));
    assert!(
        error("#[value(try_from = Self::new, error = A, error = B)] struct Value(u8);")
            .contains("duplicate value `error` option")
    );
}

#[test]
fn rejects_malformed_flags_views_and_function_expressions() {
    for selection in ["from = true", "into_inner(name)"] {
        assert!(error(&format!("#[value({selection})] struct Value(u8);"))
            .contains("does not take a value"));
    }
    for selection in ["as_ref = true", "as_ref()"] {
        assert!(error(&format!("#[value({selection})] struct Value(u8);"))
            .contains("expected as_ref or as_ref(deref)"));
    }
    assert!(error("#[value(as_ref(clone))] struct Value(u8);").contains("unknown as_ref option"));
    assert!(error("#[value(as_ref(deref, deref))] struct Value(u8);")
        .contains("duplicate as_ref `deref` option"));
    assert!(
        error("#[value(as_ref(deref = true))] struct Value(u8);").contains("does not take a value")
    );
    for selection in [
        "try_from = |value| Ok(Self(value)), error = ()",
        "from_str = make_parser(), error = ()",
    ] {
        assert!(error(&format!("#[value({selection})] struct Value(u8);"))
            .contains("requires a function path"));
    }
}
