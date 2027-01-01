Rust macros for construction, field access, validation, and trait implementations.
The crate supports `no_std`. Your own field types and callbacks may need `alloc` or `std`.

## Build a request

```rust
use ergonomics::{Builder, With};

#[derive(Builder, With)]
struct SearchRequest {
    #[builder(into)]
    query: String,
    #[builder(default = 25)]
    page_size: u32,
    cursor: Option<String>,
    #[builder(default)]
    #[with]
    include_archived: bool,
}

let request = SearchRequest::builder()
    .query("rust async")
    .maybe_cursor(None)
    .build()
    .with_include_archived(true);
assert_eq!(request.query, "rust async");
assert_eq!(request.page_size, 25);
assert!(request.include_archived);
```

The builder requires `query` at compile time. The `#[with]` field gets a consuming
update method. Defaults run only for omitted inputs.

## Find a macro

| Task | Macros |
| --- | --- |
| Construct a struct or call a function with named inputs | [Builder](derive.Builder.html), [builder](attr.builder.html) |
| Read fields or expose a group of references | [Access](derive.Access.html), [FieldGroup](derive.FieldGroup.html), [forward](attr.forward.html) |
| Check values and apply changes | [Validated](derive.Validated.html), [Validate](derive.Validate.html), [With](derive.With.html), [Patch](derive.Patch.html) |
| Reuse operations | [delegate](attr.delegate.html), [method](attr.method.html), [extension](attr.extension.html) |
| Convert values and inspect enums | [Value](derive.Value.html), [Variants](derive.Variants.html), [EnumCode](derive.EnumCode.html) |
| Format values and errors | [Debug](derive.Debug.html), [Display](derive.Display.html), [Error](derive.Error.html) |
| Derive traits on generic types | [Clone](derive.Clone.html), [Copy](derive.Copy.html), [Default](derive.Default.html), [PartialEq](derive.PartialEq.html), [Eq](derive.Eq.html), [Hash](derive.Hash.html), [PartialOrd](derive.PartialOrd.html), [Ord](derive.Ord.html) |
