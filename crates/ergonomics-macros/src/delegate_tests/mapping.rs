use super::*;

#[test]
fn owner_target_uses_the_selected_method_without_a_synthetic_member() {
    let output = implementation(
        "to = self,",
        "impl Client { #[delegate(method = request, args(Method::GET, path))] fn get(&self, path: &str) -> Request; }",
    );
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("method")
    };
    assert_eq!(compact(&method.block), "{self.request(Method::GET,path)}");
}

#[test]
fn owner_target_rejects_obvious_recursion_including_raw_names() {
    for source in [
        "impl Owner { fn run(&self); }",
        "impl Owner { #[delegate(method = run, args())] fn run(&self); }",
        "impl Owner { #[delegate(method = r#run)] fn run(&self); }",
        "impl Owner { #[delegate(method = run)] fn r#run(&self); }",
        "impl Action for Owner { fn run(&self); }",
    ] {
        rejected(
            "to = self",
            source,
            "would call the same method recursively",
        );
    }
}

#[test]
fn mapping_replaces_arguments_and_accepts_empty_and_trailing_lists() {
    for (mapping, expected) in [
        ("args()", "{self.inner.run()}"),
        ("args(second, first,)", "{self.inner.run(second,first)}"),
        (
            "args(first.as_ref(), make()?)",
            "{self.inner.run(first.as_ref(),make()?)}",
        ),
        ("args((first, second))", "{self.inner.run((first,second))}"),
    ] {
        let output = method(&format!(
            "impl Owner {{ #[delegate({mapping})] fn run(&self, first: T, second: U); }}"
        ));
        assert_eq!(compact(output.block), expected);
    }
}

#[test]
fn mapped_bindings_retain_mutability_and_expression_scope() {
    let output = method(
        "impl Owner { #[delegate(args({ value.clear(); value }, Self::LIMIT))] fn run(&self, mut value: Buffer); }",
    );
    assert_eq!(compact(output.sig.inputs), "&self,mutvalue:Buffer");
    assert_eq!(
        compact(output.block),
        "{self.inner.run({value.clear();value},Self::LIMIT)}"
    );
}

#[test]
fn mapped_async_generics_keep_the_existing_explicit_turbofish() {
    let output = method(
        "impl Owner { #[delegate(method = decode, args(input, 4))] async fn run<'a, T, const N: usize>(&self, input: &'a str) -> T; }",
    );
    assert_eq!(
        compact(output.block),
        "{self.inner.decode::<T,{N}>(input,4).await}"
    );
}

#[test]
fn selected_trait_method_uses_normal_call_lookup_and_mapped_arguments() {
    let output = implementation(
        "to = self",
        "impl Encode for Owner { #[delegate(method = write, args(value as u8))] fn encode(&mut self, value: bool); }",
    );
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("method")
    };
    assert_eq!(compact(&method.block), "{self.write(valueasu8)}");
}

#[test]
fn projection_replaces_owner_target_and_keeps_mutable_mapped_bindings() {
    let output = implementation(
        "to = self",
        "impl Owner { #[delegate(project = Self::project, args(value))] fn run(mut self: Pin<&Self>, mut value: Input); }",
    );
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("method")
    };
    assert!(compact(&method.sig.inputs).contains("mutself:Pin<&Self>,mutvalue:Input"));
    assert!(compact(&method.block).ends_with(".run(value)}"));
}

#[test]
fn argument_mapping_must_have_one_parenthesized_expression_list() {
    for (helper, expected) in [
        (
            "args(value), args(value)",
            "duplicate delegate `args` option",
        ),
        ("args = value", "expected parentheses"),
        ("args", "expected parentheses"),
        ("args(value, +)", "expected an expression"),
    ] {
        rejected(
            "to = inner",
            &format!("impl Owner {{ #[delegate({helper})] fn run(&self, value: u8); }}"),
            expected,
        );
    }
    rejected(
        "to = inner, args()",
        "impl Owner { fn run(&self); }",
        "unknown delegate option",
    );
}
