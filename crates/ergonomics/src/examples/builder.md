Build a named struct by setting each input at most once.

Call `Type::builder()`, provide the required inputs, then call `.build()`.
An omitted `Option<T>` defaults to `None`. Its setters accept either `T` or,
with the `maybe_` prefix, `Option<T>`. Use `#[builder(into)]` for conversion
and `#[builder(default = expr)]` for a lazy fallback.

For checked construction, put [`#[builder]`](attr.builder.html) on an impl
and select the constructor that should run.

## Conditional fields and shared defaults

Only enabled fields contribute setters and bounds. `#[default(builder)]`
lets [Default](derive.Default.html) reuse explicit builder defaults.

```rust
#[derive(ergonomics::Builder, ergonomics::Default, ergonomics::Access)]
#[default(builder)]
struct Settings {
    #[cfg_attr(all(), builder(default = 4))]
    #[get(copy)]
    workers: u16,

    #[cfg(any())]
    #[get(copy)]
    unavailable: MissingOnPurpose,
}

assert_eq!(Settings::default().workers(), 4);
assert_eq!(Settings::builder().workers(8).build().workers(), 8);
```

