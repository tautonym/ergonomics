use super::*;

/// Self in the user's declaration denotes the constructed type, not a builder.
/// Paths inside opaque macro input cannot be rewritten reliably and are rejected.
pub(super) struct NormalizeSelf {
    target: Option<Path>,
    error: Option<syn::Error>,
}

impl NormalizeSelf {
    pub(super) fn new(target: Option<Type>) -> Self {
        let target = target.map(|target| {
            let Type::Path(target) = target else {
                unreachable!("the construction target is a named type")
            };
            target.path
        });
        Self {
            target,
            error: None,
        }
    }

    pub(super) fn finish(self) -> syn::Result<()> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

impl VisitMut for NormalizeSelf {
    fn visit_item_mut(&mut self, _item: &mut syn::Item) {
        // A local item has its own Self scope. In particular, a nested impl or
        // trait must keep its own Self rather than inheriting the outer target.
    }

    fn visit_path_mut(&mut self, path: &mut Path) {
        syn::visit_mut::visit_path_mut(self, path);
        if path.leading_colon.is_some()
            || path
                .segments
                .first()
                .is_none_or(|segment| segment.ident != "Self")
        {
            return;
        }
        let Some(target) = &self.target else {
            combine_error(
                &mut self.error,
                syn::Error::new_spanned(
                    path,
                    "function builder signatures and defaults cannot refer to Self; use an explicit type",
                ),
            );
            return;
        };
        let trailing = path.segments.iter().skip(1).cloned().collect::<Vec<_>>();
        let mut replacement = target.clone();
        // The turbofish is accepted in type paths as well as expression paths.
        // Using it here handles constants, struct expressions, and associated
        // functions without making the replacement depend on its parent node.
        for segment in &mut replacement.segments {
            if let PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
                arguments.colon2_token = Some(Default::default());
            }
        }
        replacement.segments.extend(trailing);
        *path = replacement;
    }

    fn visit_macro_mut(&mut self, mac: &mut syn::Macro) {
        if let Some(span) = contains_self(mac.tokens.clone()) {
            combine_error(
                &mut self.error,
                syn::Error::new(
                    span,
                    "Builder cannot rewrite Self inside macro input; use the explicit constructed type",
                ),
            );
        }
        syn::visit_mut::visit_macro_mut(self, mac);
    }
}

pub(super) fn contains_self(tokens: TokenStream) -> Option<Span> {
    for token in tokens {
        match token {
            proc_macro2::TokenTree::Ident(ident) if ident == "Self" => return Some(ident.span()),
            proc_macro2::TokenTree::Group(group) => {
                if let Some(span) = contains_self(group.stream()) {
                    return Some(span);
                }
            }
            _ => {}
        }
    }
    None
}
