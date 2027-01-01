use super::expansion;
use super::support::{bounds, implementation, methods};
use quote::{quote, ToTokens};

#[test]
fn unselected_and_empty_tuple_structs_generate_nothing() {
    for source in [
        "struct Tuple(u8);",
        "struct Empty();",
        "struct Pair<A, B>(A, B);",
    ] {
        assert!(expansion(source).unwrap().is_empty());
    }
}

#[test]
fn every_getter_mode_uses_the_selected_tuple_member() {
    for (mode, ty, output, expected_bounds, body) in [
        ("", "T", quote!(-> &T), vec![], quote!({ &self.1 })),
        (
            ", copy",
            "T",
            quote!(-> T),
            vec![quote!(T: ::core::marker::Copy).to_string()],
            quote!({ self.1 }),
        ),
        (
            ", clone",
            "Arc<T>",
            quote!(-> Arc<T>),
            vec![quote!(Arc<T>: ::core::clone::Clone).to_string()],
            quote!({ <Arc<T> as ::core::clone::Clone>::clone(&self.1) }),
        ),
        (
            ", deref",
            "T",
            quote!(-> &<T as ::core::ops::Deref>::Target),
            vec![quote!(T: ::core::ops::Deref).to_string()],
            quote!({ <T as ::core::ops::Deref>::deref(&self.1) }),
        ),
        (
            ", option_ref",
            "Option<T>",
            quote!(-> ::core::option::Option<&T>),
            vec![],
            quote!({
                match &self.1 {
                    ::core::option::Option::Some(_) => ::core::option::Option::as_ref(&self.1),
                    ::core::option::Option::None => ::core::option::Option::None,
                }
            }),
        ),
        (
            ", option_deref",
            "Option<T>",
            quote!(-> ::core::option::Option<&<T as ::core::ops::Deref>::Target>),
            vec![quote!(T: ::core::ops::Deref).to_string()],
            quote!({
                match &self.1 {
                    ::core::option::Option::Some(_) => ::core::option::Option::as_deref(&self.1),
                    ::core::option::Option::None => ::core::option::Option::None,
                }
            }),
        ),
    ] {
        let item = implementation(&format!(
            "struct Tuple<T>(u8, #[get(name = read{mode})] {ty});"
        ));
        let method = methods(&item)[0];
        assert_eq!(method.sig.ident, "read");
        assert_eq!(
            method.sig.output.to_token_stream().to_string(),
            output.to_string()
        );
        assert_eq!(bounds(method), expected_bounds);
        assert_eq!(method.block.to_token_stream().to_string(), body.to_string());
        assert!(item.generics.where_clause.is_none());
    }
}

#[test]
fn indices_include_unselected_fields_and_work_above_nine() {
    let prefix = "u8, ".repeat(12);
    let item = implementation(&format!(
        "struct Many({prefix} #[get(name = last)] #[into(name = take_last)] String);"
    ));
    let methods = methods(&item);
    assert_eq!(methods.len(), 2);
    assert_eq!(
        methods[0].block.to_token_stream().to_string(),
        "{ & self . 12 }"
    );
    assert_eq!(
        methods[1].block.to_token_stream().to_string(),
        "{ self . 12 }"
    );
}

#[test]
fn tuple_getter_and_projection_names_remain_independent() {
    let item = implementation(
        "struct Tuple<T>(#[get(name = read, clone)] #[into(name = take)] T,
                         #[into(name = other)] String);",
    );
    let methods = methods(&item);
    assert_eq!(
        methods
            .iter()
            .map(|method| method.sig.ident.to_string())
            .collect::<Vec<_>>(),
        ["read", "take", "other"]
    );
    assert!(methods[0].sig.receiver().unwrap().reference.is_some());
    assert!(methods[1..]
        .iter()
        .all(|method| method.sig.receiver().unwrap().reference.is_none()));
}

#[test]
fn operations_keep_field_order_and_getter_before_projection() {
    let item = implementation(
        "struct Tuple(u8, #[into(name = take_second)] String, bool,
                     #[into(name = take_fourth)] #[get(name = fourth)] Vec<u8>);",
    );
    let methods = methods(&item);
    assert_eq!(
        methods
            .iter()
            .map(|method| method.sig.ident.to_string())
            .collect::<Vec<_>>(),
        ["take_second", "fourth", "take_fourth"]
    );
    assert_eq!(
        methods[0].block.to_token_stream().to_string(),
        "{ self . 1 }"
    );
    assert_eq!(
        methods[1].block.to_token_stream().to_string(),
        "{ & self . 3 }"
    );
    assert_eq!(
        methods[2].block.to_token_stream().to_string(),
        "{ self . 3 }"
    );
}

#[test]
fn raw_method_names_do_not_change_numeric_field_access() {
    let item =
        implementation("struct r#type(#[get(name = r#match)] #[into(name = r#loop)] String);");
    let methods = methods(&item);
    assert_eq!(methods[0].sig.ident.to_string(), "r#match");
    assert_eq!(methods[1].sig.ident.to_string(), "r#loop");
    assert_eq!(
        methods[0].block.to_token_stream().to_string(),
        "{ & self . 0 }"
    );
    assert_eq!(
        methods[1].block.to_token_stream().to_string(),
        "{ self . 0 }"
    );
}

#[test]
fn owner_types_and_projection_sized_requirements_remain_exact() {
    let item = implementation(
        "struct Tuple<T: Source>(#[get(name = item)] T::Item,
                                 #[into(name = next)] Option<Box<Self>>) where T::Item: Send;",
    );
    assert_eq!(
        item.generics.where_clause.to_token_stream().to_string(),
        "where T :: Item : Send"
    );
    let methods = methods(&item);
    assert_eq!(
        methods[0].sig.output.to_token_stream().to_string(),
        "-> & T :: Item"
    );
    assert!(bounds(methods[0]).is_empty());
    assert_eq!(
        methods[1].sig.output.to_token_stream().to_string(),
        "-> Option < Box < Self > >"
    );
    assert_eq!(
        bounds(methods[1]),
        [
            "Self : :: core :: marker :: Sized",
            "Option < Box < Self > > : :: core :: marker :: Sized",
        ]
    );
}

#[test]
fn optional_tuple_views_keep_inner_borrows_and_core_patterns() {
    let item = implementation(
        "struct Tuple<'a, T: ?Sized>(
            #[get(name = nested, option_ref)] ::core::option::Option<&'a T>,
            #[get(name = target, option_deref)] (std::option::Option<&'a T>),
        ) where T: 'a;",
    );
    let methods = methods(&item);
    assert_eq!(
        methods[0].sig.output.to_token_stream().to_string(),
        "-> :: core :: option :: Option < & & 'a T >"
    );
    assert!(bounds(methods[0]).is_empty());
    assert_eq!(bounds(methods[1]), ["& 'a T : :: core :: ops :: Deref"]);
    for (index, method) in methods.iter().enumerate() {
        let body = method.block.to_token_stream().to_string();
        assert!(body.contains(&format!("match & self . {index}")));
        assert!(body.contains(":: core :: option :: Option :: None"));
        assert!(method.sig.generics.lifetimes().next().is_none());
    }
}

#[test]
fn unselected_tuple_field_types_add_no_access_bounds() {
    let item = implementation("struct Tuple<Unused, T>(Unused, #[get(name = selected)] T);");
    assert!(item.generics.where_clause.is_none());
    assert!(bounds(methods(&item)[0]).is_empty());
    assert_eq!(methods(&item).len(), 1);
}
