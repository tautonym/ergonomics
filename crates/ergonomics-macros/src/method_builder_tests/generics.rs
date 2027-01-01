use super::*;
use syn::{GenericParam, Item, ReturnType, Type};

#[test]
fn entry_has_only_operation_generics_and_builder_orders_lifetimes_first() {
    let generated = file(quote! {
        impl<'owner, T: ?Sized> Worker<'owner, T> {
            #[builder]
            pub fn read<'input, U, const N: usize>(&self, value: &'input U) -> usize
            where U: AsRef<T> { N }
        }
    });
    let entry = method(&generated, "read_builder");
    let named = entry
        .sig
        .generics
        .params
        .iter()
        .filter_map(|parameter| match parameter {
            GenericParam::Type(value) => Some(value.ident.to_string()),
            GenericParam::Const(value) => Some(value.ident.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(named, ["U", "N"]);
    let builder = generated
        .items
        .iter()
        .find_map(|item| match item {
            Item::Struct(item) if item.ident == "WorkerReadBuilder" => Some(item),
            _ => None,
        })
        .unwrap();
    let mut types_seen = false;
    for parameter in &builder.generics.params {
        if matches!(parameter, GenericParam::Lifetime(_)) {
            assert!(!types_seen);
        } else {
            types_seen = true;
        }
    }
    let call = method(&generated, "call");
    assert!(quote!(#call)
        .to_string()
        .contains(":: read :: < U , { N } >"));
}

#[test]
fn borrowed_output_elision_uses_the_receiver_lifetime() {
    let generated = file(quote! {
        impl Worker { #[builder] pub fn read(&self) -> &str { &self.name } }
    });
    let entry = method(&generated, "read_builder");
    let receiver_lifetime = &entry.sig.receiver().unwrap().reference.as_ref().unwrap().1;
    let ReturnType::Type(_, output) = method(&generated, "call").sig.output else {
        panic!()
    };
    let Type::Reference(output) = *output else {
        panic!()
    };
    assert_eq!(output.lifetime, *receiver_lifetime);
    let ReturnType::Type(_, output) = method(&generated, "read").sig.output else {
        panic!()
    };
    let Type::Reference(output) = *output else {
        panic!()
    };
    assert!(output.lifetime.is_none());
}

#[test]
fn explicit_receiver_lifetime_is_preserved() {
    let generated = file(quote! {
        impl Worker { #[builder] pub fn read<'a>(&'a self) -> &'a str { &self.name } }
    });
    assert_eq!(
        method(&generated, "read_builder").sig.generics.params.len(),
        1
    );
    let ReturnType::Type(_, output) = method(&generated, "call").sig.output else {
        panic!()
    };
    assert_eq!(*output, ::syn::parse_quote!(&'a str));
}

#[test]
fn receiver_lifetime_avoids_higher_ranked_names() {
    let generated = file(quote! {
        impl Worker {
            #[builder]
            pub fn inspect<T>(&self, action: T) where T: for<'__ergonomics_receiver> Fn(&'__ergonomics_receiver str) {}
        }
    });
    let entry = method(&generated, "inspect_builder");
    let lifetime = entry
        .sig
        .receiver()
        .unwrap()
        .reference
        .as_ref()
        .unwrap()
        .1
        .as_ref()
        .unwrap();
    assert_eq!(lifetime.ident, "__ergonomics_receiver_");
}

#[test]
fn nested_callback_elision_stays_locally_quantified() {
    let generated = file(quote! {
        impl Worker {
            #[builder] pub fn mapping(&self, callback: fn(&str) -> &str) -> fn(&str) -> &str { callback }
        }
    });
    let call = method(&generated, "call");
    let ReturnType::Type(_, output) = call.sig.output else {
        panic!()
    };
    assert_eq!(*output, ::syn::parse_quote!(fn(&str) -> &str));
}

#[test]
fn qualified_specialized_owner_remains_exact() {
    let rendered = expansion(quote! {
        impl<T> crate::model::Worker<Vec<T>> {
            #[builder] pub fn read(&self, value: T) -> T { value }
        }
    })
    .to_string();
    assert!(rendered.contains("< crate :: model :: Worker < Vec < T > > > :: read"));
}
