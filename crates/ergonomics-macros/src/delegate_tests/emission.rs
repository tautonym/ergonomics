use super::*;

#[test]
fn shared_mutable_and_owned_receivers_are_preserved_without_bounds() {
    for receiver in [
        "&self",
        "&mut self",
        "self",
        "mut self",
        "&'a self",
        "&'a mut self",
    ] {
        let source = format!("impl Owner {{ pub fn take<'a>({receiver}, item: Item) -> Item; }}");
        let output = method(&source);
        assert_eq!(compact(&output.block), "{self.inner.take(item)}");
        assert!(output.sig.generics.where_clause.is_none());
        assert_eq!(
            compact(output.sig.inputs.first().unwrap()),
            receiver.replace(' ', "")
        );
    }
}

#[test]
fn unit_and_const_signatures_keep_their_authored_shape() {
    let unit = method("impl Owner { pub fn reset(&mut self); }");
    assert!(matches!(unit.sig.output, syn::ReturnType::Default));
    assert_eq!(compact(unit.block), "{self.inner.reset()}");
    let constant = method("impl Owner { pub const fn phase(&self) -> u8; }");
    assert!(constant.sig.constness.is_some());
    assert_eq!(compact(constant.block), "{self.inner.phase()}");
}

#[test]
fn async_call_is_awaited_inside_the_native_async_method() {
    let output = method("impl Owner { pub async fn stopped(&self); }");
    assert!(output.sig.asyncness.is_some());
    assert_eq!(compact(output.block), "{self.inner.stopped().await}");
}

#[test]
fn called_name_and_nested_members_remain_explicit() {
    for (args, source, expected) in [
        (
            "to = inner.client",
            "impl Owner { #[delegate(method = ready)] fn is_ready(&self) -> bool; }",
            "{self.inner.client.ready()}",
        ),
        (
            "to = 0.1",
            "impl Owner { fn value(&self) -> u8; }",
            "{self.0.1.value()}",
        ),
        (
            "to = r#match.0",
            "impl Owner { #[delegate(method = r#type)] fn kind(&self) -> u8; }",
            "{self.r#match.0.r#type()}",
        ),
    ] {
        let output = implementation(args, source);
        let ImplItem::Fn(method) = &output.items[0] else {
            panic!("method")
        };
        assert_eq!(compact(&method.block), expected);
        assert!(method.attrs.is_empty());
    }
}

#[test]
fn type_and_const_generics_forward_explicitly_while_lifetimes_infer() {
    let output = method("impl Owner { fn decode<'a, T, const N: usize>(&'a self, bytes: &'a [u8]) -> T where T: Decode<N>; }");
    assert_eq!(
        compact(&output.block),
        "{self.inner.decode::<T,{N}>(bytes)}"
    );
    assert_eq!(
        compact(output.sig.generics.where_clause),
        "whereT:Decode<N>"
    );
}

#[test]
fn impl_generics_owner_scope_and_opaque_types_stay_authored() {
    let source = "impl<'a, T: ?Sized, const N: usize> crate::Owner<'a, T, N> where T: 'a { fn view(&'a self, other: &Self, value: impl Input) -> impl Iterator<Item = Self::Output> + use<'a, T, N>; }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("to = inner", source);
    assert_eq!(output.self_ty, original.self_ty);
    assert_eq!(output.generics, original.generics);
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("method")
    };
    assert!(compact(&method.sig).contains("implIterator<Item=Self::Output>+use<'a,T,N>"));
    assert_eq!(compact(&method.block), "{self.inner.view(other,value)}");
}

#[test]
fn authored_methods_and_constants_are_kept_token_identical() {
    let source = "impl Owner { #[cfg(any())] #[unknown] fn local(&self) { custom!(); } const VALUE: u8 = 1; fn value(&self) -> u8; }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("to = inner", source);
    assert_eq!(output.items[0], original.items[0]);
    assert_eq!(output.items[1], original.items[1]);
}

#[test]
fn conditional_authored_alternatives_are_selected_by_rust() {
    let source = "impl Owner { #[cfg(any())] fn local(&self) {} #[cfg(all())] fn local(&self) {} fn run(&self); }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("to = inner", source);
    assert_eq!(output.items[0], original.items[0]);
    assert_eq!(output.items[1], original.items[1]);
}

#[test]
fn argument_mutability_is_removed_without_changing_the_owned_receiver() {
    let output = method("impl Owner { fn send(mut self, mut r#type: Payload) -> Payload; }");
    assert_eq!(compact(&output.sig.inputs), "mutself,r#type:Payload");
    assert_eq!(compact(output.block), "{self.inner.send(r#type)}");
}

#[test]
fn signature_type_macros_stay_in_the_same_inherent_scope() {
    let output =
        method("impl Owner { fn convert(&self, value: input_type!()) -> output_type!(); }");
    assert_eq!(compact(output.sig.output), "->output_type!()");
    assert_eq!(compact(output.block), "{self.inner.convert(value)}");
}
