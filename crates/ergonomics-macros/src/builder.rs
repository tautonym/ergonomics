//! Construction generation shared by struct, constructor, and function frontends.
//!
//! State is stored as a tuple of `Missing<Field>` / `Set<T>` values. Setters only exist
//! for a Missing slot. Finishing consumes the tuple without an unwrap, a clone,
//! or an allocation introduced by the generator. Concrete outputs use sealed,
//! field-specific method bounds to explain an omitted required input.

use std::collections::{HashMap, HashSet};

use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit_mut::VisitMut;
use syn::{
    parse_quote, Attribute, Data, DeriveInput, Expr, ExprPath, Field, Fields, GenericArgument,
    GenericParam, Generics, Meta, Path, PathArguments, Token, Type, Visibility,
};

/// Expand a builder whose finalizer assembles the annotated struct.
pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    expand_inner(input, Target::Struct)
}

/// A constructor's owner is independent of its synthetic input schema.
/// For example, impl<T> Store<Vec<T>> must keep that exact owner rather than
/// reconstructing Store<T> from the builder's generic parameters.
pub(crate) struct ConstructorTarget {
    pub target_ty: Type,
    pub implementation: Generics,
    pub entry_generics: Generics,
    pub constructor: ExprPath,
    pub return_ty: Type,
    pub check_result: bool,
    pub docs: Vec<Attribute>,
    pub finish_attrs: Vec<Attribute>,
}

/// Expand the same construction machinery with an explicit constructor target.
///
/// Inputs are finalized into fresh local identifiers in declaration order.
/// Passing them positionally keeps field names from capturing constants or
/// generic parameters and does not introduce dependent-default bindings.
pub(crate) fn expand_constructor(
    input: DeriveInput,
    target: ConstructorTarget,
) -> syn::Result<TokenStream> {
    expand_inner(input, Target::Constructor(Box::new(target)))
}

/// A function frontend changes the entry point and finish operation, while
/// retaining the same field parsing, storage, transitions, and lazy defaults.
pub(crate) struct FunctionTarget {
    pub function: Path,
    pub builder_name: Ident,
    pub entry_name: Ident,
    pub return_ty: Type,
    pub is_async: bool,
    pub docs: Vec<Attribute>,
    pub finish_attrs: Vec<Attribute>,
}

pub(crate) fn expand_function(
    input: DeriveInput,
    target: FunctionTarget,
) -> syn::Result<TokenStream> {
    expand_inner(input, Target::Function(Box::new(target)))
}

pub(crate) fn expand_method(input: DeriveInput, target: MethodTarget) -> syn::Result<TokenStream> {
    expand_inner(input, Target::Method(Box::new(target)))
}

enum Target {
    Struct,
    Constructor(Box<ConstructorTarget>),
    Function(Box<FunctionTarget>),
    Method(Box<MethodTarget>),
}

#[derive(Clone)]
enum DefaultValue {
    Trait,
    Expression(Expr),
    Optional,
}

#[derive(Default)]
struct FieldOptions {
    default: Option<DefaultValue>,
    default_span: Option<Span>,
    into: Option<Span>,
    required: Option<Span>,
}

struct InputField {
    ident: Ident,
    ty: Type,
    opaque: Option<syn::TypeParam>,
    optional_inner: Option<Type>,
    default: Option<DefaultValue>,
    into: bool,
    docs: Vec<Attribute>,
    span: Span,
}

impl InputField {
    fn required(&self) -> bool {
        self.default.is_none()
    }
}

#[path = "builder/bounds.rs"]
mod bounds;
use bounds::add_field_bounds;

#[path = "builder/setters.rs"]
mod setters;
use setters::*;

#[path = "builder/completion.rs"]
mod completion;
use completion::*;

#[path = "builder/options.rs"]
mod options;
use options::*;

#[path = "builder/names.rs"]
mod names;
use names::*;

#[path = "builder/normalize.rs"]
mod normalize;
use normalize::*;

#[path = "builder/expansion.rs"]
mod expansion;
use expansion::expand_inner;
#[path = "builder/surface.rs"]
mod surface;
use surface::Surface;

#[path = "builder/method.rs"]
mod method;
pub(crate) use method::MethodTarget;

#[path = "builder/constructor.rs"]
mod constructor;

#[path = "builder/target.rs"]
mod target;
use target::ResolvedTarget;

#[path = "builder/opaque.rs"]
pub(crate) mod opaque;

#[path = "builder/shared.rs"]
pub(crate) mod shared;

#[cfg(test)]
#[path = "builder_tests.rs"]
mod tests;
