//! Anonymous call inputs select a concrete type at their setter, not entry.

use super::*;

#[derive(Clone, Copy)]
pub(crate) enum Callable {
    Constructor,
    Function,
    Method,
}

impl Callable {
    fn name(self) -> &'static str {
        match self {
            Self::Constructor => "constructor",
            Self::Function => "function",
            Self::Method => "method",
        }
    }
}

/// Share anonymous-input policy while each frontend keeps its lifetime rules.
pub(crate) struct InputType {
    callable: Callable,
    top_level: bool,
    depth: usize,
}

impl InputType {
    pub(crate) fn new(callable: Callable, top_level: bool) -> Self {
        Self {
            callable,
            top_level,
            depth: 0,
        }
    }

    pub(crate) fn enter(&mut self) -> Option<String> {
        let rejected = !self.top_level || self.depth != 0;
        self.depth += 1;
        rejected.then(|| {
            format!(
                "{} builder impl Trait inputs must be top-level; nested impl Trait is unsupported",
                self.callable.name()
            )
        })
    }

    pub(crate) fn leave(&mut self) {
        self.depth -= 1;
    }

    pub(crate) fn bound(&self, bound: &syn::TypeParamBound) -> Option<String> {
        if self.depth == 0 {
            return None;
        }
        let restriction = match bound {
            syn::TypeParamBound::Trait(bound)
                if matches!(bound.modifier, syn::TraitBoundModifier::Maybe(_)) =>
            {
                "require Sized values; ?Sized bounds are unsupported"
            }
            syn::TypeParamBound::PreciseCapture(_) => {
                "do not support precise-capture use<...> bounds"
            }
            _ => return None,
        };
        Some(format!(
            "impl Trait {} inputs {restriction}",
            self.callable.name()
        ))
    }
}

pub(super) fn field(
    ty: &Type,
    options: &FieldOptions,
    callable: Option<Callable>,
) -> syn::Result<Option<syn::TypeParam>> {
    let Type::ImplTrait(opaque) = ty else {
        return Ok(None);
    };
    let Some(callable) = callable else {
        return Ok(None);
    };
    let kind = callable.name();
    if let Some(span) = options.default_span {
        return Err(syn::Error::new(
            span,
            format!("impl Trait {kind} inputs are required; builder defaults are unsupported"),
        ));
    }
    if let Some(span) = options.into {
        return Err(syn::Error::new(span, format!(
            "impl Trait {kind} inputs do not support #[builder(into)]; put Into<T> in the authored bound")));
    }
    let bounds = &opaque.bounds;
    Ok(Some(parse_quote!(__ErgonomicsInput: #bounds)))
}

pub(super) fn prepare(
    fields: &mut [InputField],
    used: &mut HashSet<String>,
    signature: TokenStream,
) {
    if !fields.iter().any(|field| field.opaque.is_some()) {
        return;
    }
    reserve(signature, used);
    for (index, field) in fields.iter_mut().enumerate() {
        if let Some(parameter) = &mut field.opaque {
            parameter.ident = fresh_ident(&format!("__ErgonomicsInput{index}"), used);
            let ident = &parameter.ident;
            field.ty = parse_quote!(#ident);
        }
    }
}

fn reserve(tokens: TokenStream, used: &mut HashSet<String>) {
    for token in tokens {
        match token {
            proc_macro2::TokenTree::Ident(ident) => {
                used.insert(ident.unraw().to_string());
            }
            proc_macro2::TokenTree::Group(group) => reserve(group.stream(), used),
            _ => {}
        }
    }
}
