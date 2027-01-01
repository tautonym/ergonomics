use super::*;

#[test]
fn shared_and_mutable_pins_prove_input_and_output_types_without_bindings() {
    for (receiver, inner, output) in [
        ("Pin<&Self>", "&Self", "&_"),
        ("Pin<&mut Self>", "&mutSelf", "&mut_"),
        ("Pinned<&'a mut Self>", "&'amutSelf", "&mut_"),
    ] {
        let method = method(&format!(
            "impl Owner {{ #[delegate(project = Self::project)] fn poll<'a>(self: {receiver}, value: Input) -> Output; }}"
        ));
        let expected = format!(
            "{{::core::convert::identity::<::core::pin::Pin<{output}>>(Self::project(::core::convert::identity::<::core::pin::Pin<{inner}>>(self))).poll(value)}}"
        );
        assert_eq!(compact(&method.block), expected);
        assert!(method.sig.generics.where_clause.is_none());
    }
}

#[test]
fn projection_replaces_the_entire_group_target_and_keeps_method_aliases() {
    let output = implementation(
        "to = stored.0.inner",
        "impl Owner { #[delegate(method = poll_inner, project = <Self as Project>::project)] fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>); fn size(&self) -> usize; }",
    );
    let ImplItem::Fn(poll) = &output.items[0] else {
        panic!("poll method")
    };
    let ImplItem::Fn(size) = &output.items[1] else {
        panic!("size method")
    };
    let body = compact(&poll.block);
    assert!(body.contains("<SelfasProject>::project("));
    assert!(body.ends_with(".poll_inner(cx)}"));
    assert!(!body.contains("stored"));
    assert_eq!(compact(&size.block), "{self.stored.0.inner.size()}");
}

#[test]
fn pinned_generic_signature_and_forwarding_stay_authored() {
    let output = method(
        "impl Owner { #[delegate(project = crate::project::<T>)] pub fn poll<'a, T, const N: usize>(self: Pin<&'a mut Self>, value: &'a T) -> Self::Output where T: Trait<N>; }",
    );
    assert_eq!(compact(output.vis), "pub");
    assert_eq!(compact(output.sig.output), "->Self::Output");
    assert_eq!(compact(output.sig.generics.where_clause), "whereT:Trait<N>");
    let body = compact(output.block);
    assert!(body.contains("crate::project::<T>("));
    assert!(body.ends_with(".poll::<T,{N}>(value)}"));
}

#[test]
fn async_projection_stays_inside_one_native_async_body() {
    let output = method(
        "impl Owner { #[delegate(project = Self::project)] pub async fn send(self: Pin<&mut Self>, item: Item) -> Result<(), Error>; }",
    );
    assert!(output.sig.asyncness.is_some());
    let body = compact(&output.block);
    assert!(body.ends_with(".send(item).await}"));
    assert_eq!(body.matches("Self::project(").count(), 1);
    assert_eq!(body.matches(".send(").count(), 1);
    assert_eq!(output.block.stmts.len(), 1);
}

#[test]
fn const_and_method_attributes_are_retained_once() {
    let output = method(
        "impl Owner { #[must_use] #[inline] #[delegate(project = Self::project)] pub const fn value(self: Pin<&Self>) -> u8; }",
    );
    assert!(output.sig.constness.is_some());
    assert_eq!(output.attrs.len(), 2);
    assert!(output.attrs[0].path().is_ident("must_use"));
    assert!(output.attrs[1].path().is_ident("inline"));
    assert!(compact(output.block).ends_with(".value()}"));
}

#[test]
fn pinned_trait_methods_retain_associated_types_and_handwritten_projections() {
    let source = "impl<T: Future> Future for Owner<T> { type Output = T::Output; #[delegate(project = Self::project)] fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>; fn project(self: Pin<&mut Self>) -> Pin<&mut T> { self.get_mut().inner.as_mut() } }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("to = inner", source);
    assert_eq!(output.trait_, original.trait_);
    assert_eq!(output.generics, original.generics);
    assert_eq!(output.items[0], original.items[0]);
    assert_eq!(output.items[2], original.items[2]);
    let ImplItem::Fn(poll) = &output.items[1] else {
        panic!("poll method")
    };
    assert_eq!(compact(&poll.sig.output), "->Poll<Self::Output>");
}
