#![forbid(unsafe_code)]
//! Procedural macro frontends; feature implementations live in local modules.

use frontend::expand_derive;
use proc_macro::TokenStream;

mod access;
mod bound_liveness;
mod builder;
mod constructor;
mod debug;
mod defaults;
mod delegate;
mod display;
mod enum_code;
mod equality;
mod error;
mod extension;
mod field_group;
mod formatting;
mod forward;
mod frontend;
mod function;
mod method;
mod method_builder;
mod ordering;
mod ownership;
mod patch;
mod validate;
mod validated;
mod value;
mod variants;
mod with;

/// Generate Debug with field policies, summaries, or explicit whole-value output.
///
/// `explicit` requires field policies; summaries borrow once and flatten selected members.
/// Variant `literal` writes fixed text; type `display` forwards the whole value.
/// `unquoted` modifies redact; skip adds `..`, omit does not. `bound(...)` overrides inference.
#[proc_macro_derive(Debug, attributes(debug))]
pub fn derive_debug(input: TokenStream) -> TokenStream {
    expand_derive(input, debug::expand)
}

/// Generate standard Default from ordinary field declarations.
///
/// Fields use their exact Default or `#[default(expression)]`; enums select one
/// variant with `#[default]`. `bound(...)` replaces inferred Default predicates.
/// Named structs can opt into explicit Builder defaults with `#[default(builder)]`.
#[proc_macro_derive(Default, attributes(default, builder))]
pub fn derive_default(input: TokenStream) -> TokenStream {
    expand_derive(input, defaults::expand)
}

/// Generate standard PartialOrd with requirements on complete field types.
///
/// Compare fields lexicographically, preserving an incomparable result.
/// `bound(...)` replaces inference while retaining original bounds and PartialEq.
#[proc_macro_derive(PartialOrd, attributes(partial_ord))]
pub fn derive_partial_ord(input: TokenStream) -> TokenStream {
    expand_derive(input, ordering::expand_partial_ord)
}

/// Generate standard Ord with requirements on complete field types.
///
/// Compare fields lexicographically and enum discriminants before payloads.
/// `#[ord(bound(...))]` replaces inferred predicates. Original bounds and
/// the separate Eq and PartialOrd prerequisites remain in force.
#[proc_macro_derive(Ord, attributes(ord))]
pub fn derive_ord(input: TokenStream) -> TokenStream {
    expand_derive(input, ordering::expand_ord)
}

/// Generate standard PartialEq with requirements on the complete field types.
///
/// Compare fields in declaration order, stopping at the first mismatch.
/// `#[partial_eq(bound(...))]` replaces inferred field predicates while
/// preserving original bounds. All fields and enum variants participate.
#[proc_macro_derive(PartialEq, attributes(partial_eq))]
pub fn derive_partial_eq(input: TokenStream) -> TokenStream {
    expand_derive(input, equality::expand_partial_eq)
}

/// Generate standard Eq with complete field-type requirements.
///
/// A compatible PartialEq implementation is required separately. Explicit
/// `#[eq(bound(...))]` replaces inferred predicates, while every field must
/// still satisfy Eq under those predicates. Original bounds are retained.
#[proc_macro_derive(Eq, attributes(eq))]
pub fn derive_eq(input: TokenStream) -> TokenStream {
    expand_derive(input, equality::expand_eq)
}

/// Generate standard Hash with requirements on the complete field types.
///
/// Feed fields to the supplied hasher in declaration order; enums include
/// their discriminant before the active payload. `#[hash(bound(...))]`
/// replaces inferred predicates. Hash bytes are not a persistence format.
#[proc_macro_derive(Hash, attributes(hash))]
pub fn derive_hash(input: TokenStream) -> TokenStream {
    expand_derive(input, equality::expand_hash)
}

/// Generate standard Clone using the capabilities of the complete field types.
///
/// Each field is cloned once in declaration order. Use
/// `#[clone(bound(T: Clone))]` to replace inferred field bounds with explicit
/// predicates, for example on a recursive type. Original bounds are retained.
#[proc_macro_derive(Clone, attributes(clone))]
pub fn derive_clone(input: TokenStream) -> TokenStream {
    expand_derive(input, ownership::expand_clone)
}

/// Generate standard Copy using the capabilities of the complete field types.
///
/// The type must separately implement Clone. Use `#[copy(bound(...))]` to
/// replace inferred field bounds; original bounds and the Clone requirement
/// remain in force. Rust checks the ordinary field and Drop restrictions.
#[proc_macro_derive(Copy, attributes(copy))]
pub fn derive_copy(input: TokenStream) -> TokenStream {
    expand_derive(input, ownership::expand_copy)
}

/// Generate selected conversions and borrowed/owned views for a one-field value.
///
/// `#[value(from)]` wraps an input directly. `try_from = path` and
/// `from_str = path` delegate to ordinary functions with an explicit `error`
/// type. Select `as_ref`, `as_ref(deref)`, and `into_inner` independently.
#[proc_macro_derive(Value, attributes(value))]
pub fn derive_value(input: TokenStream) -> TokenStream {
    expand_derive(input, value::expand)
}

/// Generate ordered normalization and validation for a private-field wrapper.
///
/// `#[validated(normalize(trim), validate(check), error = E)]` selects ordinary
/// functions. `into` opts into input conversion. Rejection owns the normalized
/// candidate and first error; standard conversions and views remain separate.
#[proc_macro_derive(Validated, attributes(validated))]
pub fn derive_validated(input: TokenStream) -> TokenStream {
    expand_derive(input, validated::expand)
}

/// Generate ordered field and whole-record checks through a borrowed method.
/// `#[validate(error = E, check(path, ...))]` selects whole-record checks;
/// field `#[validate(path, ...)]` checks run first, returning the first error.
#[proc_macro_derive(Validate, attributes(validate))]
pub fn derive_validate(input: TokenStream) -> TokenStream {
    expand_derive(input, validate::expand)
}

/// Generate an explicit Display implementation for a struct or each enum variant.
///
/// Use `#[display("message {field}")]` or `#[display(transparent)]` on a
/// single-field wrapper. Templates capture fields, never ambient variables.
#[proc_macro_derive(Display, attributes(display))]
pub fn derive_display(input: TokenStream) -> TokenStream {
    expand_derive(input, display::expand)
}

/// Generate Display and Error with explicit causal relationships and conversions.
///
/// Use `#[error("message {field}")]` or `#[error(transparent)]`. Select a
/// cause with `#[source]`; `#[from]` on a sole field also generates From.
/// The caller supplies Debug, ordinarily with `#[derive(Debug)]`.
#[proc_macro_derive(Error, attributes(error, source, from))]
pub fn derive_error(input: TokenStream) -> TokenStream {
    expand_derive(input, error::expand)
}

/// Generate selected enum inspection and lossless payload extraction methods.
///
/// Select one or more operations with `#[variant(is, as_ref, try_into)]` on
/// each variant. Optional `name = method_stem` overrides the shared name stem.
/// Owned extraction returns the original enum in `Err` when it does not match.
#[proc_macro_derive(Variants, attributes(variant))]
pub fn derive_variants(input: TokenStream) -> TokenStream {
    expand_derive(input, variants::expand)
}

/// Generate only explicitly selected field getters and consuming projections.
///
/// Use `#[get]`, `#[get(copy)]`, `#[get(clone)]`, or `#[get(deref)]` to choose
/// a getter's ownership policy. Use an independent `#[into]` to move out a field
/// through ordinary Rust field access. Both helpers accept `name = method_name`.
/// `#[get(option_ref)]` borrows an Option's value; `#[get(option_deref)]` borrows
/// its Deref target. Both preserve None. Use `vis = pub(crate)` or another native
/// Rust visibility on either helper to override the owner's visibility.
#[proc_macro_derive(Access, attributes(get, into))]
pub fn derive_access(input: TokenStream) -> TokenStream {
    expand_derive(input, access::expand)
}

/// Borrow explicitly selected field groups as fixed arrays.
/// `#[group(name = items, item = &Type, count = ITEM_COUNT)]` declares a group.
#[proc_macro_derive(FieldGroup, attributes(group))]
pub fn derive_field_group(input: TokenStream) -> TokenStream {
    expand_derive(input, field_group::expand)
}

/// Generate a consuming, set-once builder for a named-field struct.
#[proc_macro_derive(Builder, attributes(builder))]
pub fn derive_builder(input: TokenStream) -> TokenStream {
    expand_derive(input, builder::expand)
}

/// Generate only explicitly selected consuming replacement methods.
/// Field `validate = path` and `error = Type` select validation before assignment;
/// checked methods return `Result<Self, Type>` and consume the owner on failure.
#[proc_macro_derive(With, attributes(with))]
pub fn derive_with(input: TokenStream) -> TokenStream {
    expand_derive(input, with::expand)
}

/// Generate selected typed patches with an explicit owned validation boundary.
///
/// Fields opt in with `#[patch]`. Container `validate = path` and `error = Type`
/// select checked application that recovers the original owner and patch on error.
/// `lookup(error = E)` adds `try_from_lookup` for field `key`/`parse` mappings;
/// callers supply text lookup and parsers, then apply the resulting typed patch.
#[proc_macro_derive(Patch, attributes(patch))]
pub fn derive_patch(input: TokenStream) -> TokenStream {
    expand_derive(input, patch::expand)
}

/// Generate explicit canonical string codes, aliases, and exact enum lookup.
///
/// Unit variants require `#[code("canonical", alias = "legacy")]`.
/// Container `#[code(display, from_str)]` independently selects standard traits.
/// Add `catalog` for owned `ALL` variants, `COUNT`, and const declaration-order
/// `index`/`from_index` methods independent of numeric discriminants.
#[proc_macro_derive(EnumCode, attributes(code))]
pub fn derive_enum_code(input: TokenStream) -> TokenStream {
    expand_derive(input, enum_code::expand)
}

/// Define a named extension trait and its implementation from one method group.
///
/// `#[ergonomics::extension(pub TextExt)]` names the trait and its visibility.
/// Impl generics become trait parameters; authored bodies and bounds remain.
/// Native async trait signatures return `impl Future` without boxing.
/// Opaque outputs retain their bounds; precise capture lists remain unsupported.
#[proc_macro_attribute]
pub fn extension(args: TokenStream, input: TokenStream) -> TokenStream {
    extension::expand(args.into(), input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Forward selected field reads through explicitly typed inherent methods.
///
/// `#[ergonomics::forward(fields = inner, copy)]` fills signature-only methods
/// from same-named fields under `self.inner`. Select `borrow` for shared views.
/// `#[forward(field = member)]` changes one leaf field. Ordinary method bodies
/// remain intact; visibility, documentation, constness, and signatures stay explicit.
#[proc_macro_attribute]
pub fn forward(args: TokenStream, input: TokenStream) -> TokenStream {
    forward::expand(args.into(), input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Delegate selected signatures with `to = inner`; `method = name` aliases a call.
/// A method's `#[delegate(project = path)]` supplies its borrowed pinned target.
/// Signatures, safe projection functions, bounds, and authored bodies stay explicit.
#[proc_macro_attribute]
pub fn delegate(args: TokenStream, input: TokenStream) -> TokenStream {
    delegate::expand(args.into(), input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Add an inherent method while retaining an ordinary module-level function.
///
/// Its first named parameter selects `self`, `&self`, or `&mut self` on a
/// nominal owner. Direct owner arguments select impl generics; others stay on the method.
/// Use `name = method_name` to rename it. Safe synchronous, const, and async
/// functions retain authored explicit or ordinary opaque outputs. Async methods
/// await the original function. Precise output capture lists remain unsupported.
#[proc_macro_attribute]
pub fn method(args: TokenStream, input: TokenStream) -> TokenStream {
    method::expand(args.into(), input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Generate named construction and calls from ordinary Rust declarations.
///
/// On a free function, generates `<name>_builder()` and a terminal `call()` method.
/// On an inherent impl, mark receiver methods with `#[builder]` for
/// `<method>_builder().call()`, retaining named generics and native async.
/// One synchronous associated constructor may also be marked for
/// `builder().build()`, retaining named generics and checked Result aliases.
#[proc_macro_attribute]
pub fn builder(args: TokenStream, input: TokenStream) -> TokenStream {
    frontend::expand_builder(args.into(), input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
