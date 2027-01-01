use super::*;
use syn::{GenericParam, ImplItem, Item, Type};

#[test]
fn receiver_starts_supplied_and_has_no_setter() {
    let generated = file(quote! {
        impl Worker { #[builder] pub fn read(&self, value: u8) -> u8 { value } }
    });
    let builder = generated
        .items
        .iter()
        .find_map(|item| match item {
            Item::Struct(item) if item.ident == "WorkerReadBuilder" => Some(item),
            _ => None,
        })
        .unwrap();
    let GenericParam::Type(state) = builder.generics.params.last().unwrap() else {
        panic!()
    };
    let Type::Tuple(state) = state.default.as_ref().unwrap() else {
        panic!()
    };
    let Type::Path(receiver) = state.elems.first().unwrap() else {
        panic!()
    };
    assert_eq!(receiver.path.segments.last().unwrap().ident, "Set");
    assert!(!generated.items.iter().any(|item| matches!(item,
        Item::Impl(item) if item.items.iter().any(|item| matches!(item,
            ImplItem::Fn(method) if method.sig.ident == "__ergonomics_receiver")))));
}

#[test]
fn retains_positional_body_and_strips_only_helpers() {
    let generated = file(quote! {
        impl Worker {
            #[builder]
            pub fn send(&mut self, #[builder(default = 7)] mut value: u8) -> u8 {
                value += 1;
                self.last = value;
                value
            }
        }
    });
    let original = method(&generated, "send");
    assert_eq!(
        original.block,
        ::syn::parse_quote!({
            value += 1;
            self.last = value;
            value
        })
    );
    assert_eq!(
        original.sig,
        ::syn::parse_quote!(fn send(&mut self, mut value: u8) -> u8)
    );
    assert!(!original
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("builder")));
}

#[test]
fn consuming_entry_preserves_owned_receiver_without_mut_binding() {
    let generated = file(quote! {
        impl Worker { #[builder] pub fn finish(mut self) -> Self { self.done = true; self } }
    });
    assert!(method(&generated, "finish")
        .sig
        .receiver()
        .unwrap()
        .mutability
        .is_some());
    let entry = method(&generated, "finish_builder");
    assert!(entry.sig.receiver().unwrap().reference.is_none());
    assert!(entry.sig.receiver().unwrap().mutability.is_none());
}

#[test]
fn async_completion_invokes_selected_method_once_and_awaits() {
    let generated = file(quote! {
        impl Worker { #[builder] pub async fn run(&self, count: usize) -> usize { count } }
    });
    let call = method(&generated, "call");
    assert!(call.sig.asyncness.is_some());
    let rendered = quote!(#call).to_string();
    assert_eq!(rendered.matches(":: run").count(), 1);
    assert_eq!(rendered.matches(". await").count(), 1);
    assert!(method(&generated, "run_builder").sig.asyncness.is_none());
}

#[test]
fn constructor_and_multiple_methods_share_one_annotated_impl() {
    let generated = file(quote! {
        impl Worker {
            #[builder] pub fn new(value: u8) -> Self { Self { value } }
            #[builder] pub fn read(&self) -> u8 { self.value }
            #[builder] pub fn replace(&mut self, value: u8) { self.value = value; }
        }
    });
    for name in ["builder", "read_builder", "replace_builder"] {
        method(&generated, name);
    }
    let names = generated
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Struct(item) => Some(item.ident.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        ["WorkerBuilder", "WorkerReadBuilder", "WorkerReplaceBuilder"]
    );
}

#[test]
fn explicit_self_types_and_defaults_refer_to_owner() {
    let rendered = expansion(quote! {
        impl<T> Worker<T> {
            #[builder] pub fn merge(&self, #[builder(default = Self::empty())] other: Self) -> Self {
                other
            }
        }
    }).to_string();
    assert!(rendered.contains("Worker :: < T > :: empty"));
    assert!(rendered.contains("< Worker < T > > :: merge"));
}

#[test]
fn raw_and_leading_underscore_names_are_predictable() {
    let generated = file(quote! {
        impl Worker {
            #[builder] pub fn r#match(&self) {}
            #[builder] pub fn _2d_plot(&self) {}
        }
    });
    method(&generated, "match_builder");
    method(&generated, "_2d_plot_builder");
    assert!(generated.items.iter().any(|item| matches!(item,
        Item::Struct(item) if item.ident == "Worker_2dPlotBuilder")));
}
