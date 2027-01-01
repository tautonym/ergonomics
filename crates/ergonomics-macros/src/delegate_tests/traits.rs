use super::*;

#[test]
fn qualified_trait_headers_and_owner_generics_stay_authored() {
    let source = "impl<'a, T: ?Sized, const N: usize> crate::service::Read<'a, T, N> for crate::Owner<'a, T, N> where T: 'a { fn view(&'a self) -> &'a T; }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("to = inner", source);
    assert_eq!(output.trait_, original.trait_);
    assert_eq!(output.self_ty, original.self_ty);
    assert_eq!(output.generics, original.generics);
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("selected trait method")
    };
    assert_eq!(compact(&method.block), "{self.inner.view()}");
}

#[test]
fn trait_methods_use_the_same_direct_lookup_and_aliases() {
    for (args, source, expected) in [
        (
            "to = inner.client",
            "impl Service for Owner { #[delegate(method = ready)] fn is_ready(&self) -> bool; }",
            "{self.inner.client.ready()}",
        ),
        (
            "to = 0.1",
            "impl Values for Owner { fn value(&self) -> u8; }",
            "{self.0.1.value()}",
        ),
        (
            "to = r#type.0",
            "impl Values for Owner { #[delegate(method = r#match)] fn kind(&self) -> u8; }",
            "{self.r#type.0.r#match()}",
        ),
    ] {
        let output = implementation(args, source);
        let ImplItem::Fn(method) = &output.items[0] else {
            panic!("selected trait method")
        };
        assert_eq!(compact(&method.block), expected);
        assert!(method.attrs.is_empty());
    }
}

#[test]
fn associated_types_constants_and_authored_bodies_are_token_identical() {
    let source = "impl Service for Owner { #[doc = \"Item\"] type Item = <Inner as Source>::Item; type View<'a, T, const N: usize> = &'a [T; N] where Self: 'a, T: 'a; const LIMIT: usize = Inner::LIMIT; fn local(&self) -> usize { Self::LIMIT } fn read(&self) -> Self::Item; }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("to = inner", source);
    assert_eq!(&output.items[..4], &original.items[..4]);
    let ImplItem::Fn(method) = &output.items[4] else {
        panic!("selected trait method")
    };
    assert_eq!(compact(&method.sig.output), "->Self::Item");
    assert_eq!(compact(&method.block), "{self.inner.read()}");
}

#[test]
fn retained_associated_items_keep_conditional_and_active_attributes() {
    let source = "impl Service for Owner { #[cfg(any())] #[custom] type Item = Missing; #[cfg(all())] type Item = u8; #[cfg(any())] const LIMIT: u8 = 0; #[cfg(all())] const LIMIT: u8 = 1; #[cfg(any())] fn local(&self) {} #[cfg(all())] fn local(&self) {} fn read(&self) -> Self::Item; }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("to = inner", source);
    assert_eq!(&output.items[..6], &original.items[..6]);
}

#[test]
fn trait_method_generics_forward_without_adding_trait_arguments_or_bounds() {
    let output = method("impl<X> Decode<X> for Owner<X> { fn read<'a, T, const N: usize>(&'a self, bytes: &'a [u8]) -> T where T: From<X>; }");
    assert_eq!(compact(&output.block), "{self.inner.read::<T,{N}>(bytes)}");
    assert_eq!(compact(output.sig.generics.where_clause), "whereT:From<X>");
}

#[test]
fn self_arguments_and_results_keep_the_wrapper_meaning() {
    let output = method("impl Map for Owner { fn map(&self, other: &Self, item: Self::Input) -> Result<Self, Self::Error> where Self: Sized; }");
    assert_eq!(
        compact(&output.sig.inputs),
        "&self,other:&Self,item:Self::Input"
    );
    assert_eq!(compact(&output.sig.output), "->Result<Self,Self::Error>");
    assert_eq!(compact(output.block), "{self.inner.map(other,item)}");
}

#[test]
fn native_async_trait_methods_await_the_component_once() {
    let output = method("impl Worker for Owner { #[delegate(method = wait)] async fn stopped(&self) -> Result<(), Self::Error>; }");
    assert!(output.sig.asyncness.is_some());
    assert_eq!(compact(&output.sig.output), "->Result<(),Self::Error>");
    assert_eq!(compact(output.block), "{self.inner.wait().await}");
}

#[test]
fn trait_receivers_and_owned_arguments_preserve_existing_forwarding() {
    for receiver in [
        "&self",
        "&mut self",
        "self",
        "mut self",
        "&'a self",
        "&'a mut self",
    ] {
        let source =
            format!("impl Take for Owner {{ fn take<'a>({receiver}, mut item: Item) -> Item; }}");
        let output = method(&source);
        assert_eq!(
            compact(output.sig.inputs.first().unwrap()),
            receiver.replace(' ', "")
        );
        assert_eq!(compact(&output.block), "{self.inner.take(item)}");
        assert!(output.sig.generics.where_clause.is_none());
        assert!(!compact(&output.sig.inputs).contains("mutitem"));
    }
}

#[test]
fn trait_default_methods_are_not_synthesized() {
    let output = implementation(
        "to = inner",
        "impl Service for Owner { fn required(&self); }",
    );
    assert_eq!(output.items.len(), 1);
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("only the authored selected method")
    };
    assert_eq!(method.sig.ident, "required");
}

#[test]
fn trait_method_attributes_and_opaque_types_remain_in_their_original_scope() {
    let output = method("impl Service for Owner { #[doc = \"Public\"] #[inline] #[track_caller] fn items(&self, input: impl Input) -> impl Iterator<Item = Self::Item>; }");
    assert_eq!(output.attrs.len(), 3);
    assert_eq!(compact(&output.sig.inputs), "&self,input:implInput");
    assert_eq!(
        compact(&output.sig.output),
        "->implIterator<Item=Self::Item>"
    );
    assert_eq!(compact(output.block), "{self.inner.items(input)}");
}
