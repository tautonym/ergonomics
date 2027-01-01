//! Constructor parameters belong to the builder entry, not the owner impl.

use super::*;
use syn::spanned::Spanned;

impl ConstructorTarget {
    pub(super) fn finish(&self, call: TokenStream) -> TokenStream {
        if !self.check_result {
            return call;
        }
        let owner = &self.target_ty;
        // The argument must be a real Result with this owner; the finalizer's
        // authored return type checks the result in the other direction too.
        // Identity returns the same value without local bindings that could
        // collide with constants or statics in the caller's lexical scope.
        quote_spanned! {self.return_ty.span()=>
            ::core::convert::identity::<::core::result::Result<#owner, _>>(#call)
        }
    }

    pub(super) fn arguments(&self, generics: &Generics) -> Option<Vec<TokenStream>> {
        if self.entry_generics.params.is_empty() {
            return None;
        }
        let mut arguments = generic_arguments(generics);
        for (parameter, argument) in generics.params.iter().zip(&mut arguments) {
            if let GenericParam::Const(parameter) = parameter {
                let name = &parameter.ident;
                // A visible type can share a const parameter's name. Braces
                // keep every generated helper application in the value namespace.
                *argument = quote!({ #name });
            }
        }
        Some(arguments)
    }

    pub(super) fn entry(
        &self,
        name: &Ident,
        vis: &Visibility,
        base_generics: &Generics,
        initial_builder: &TokenStream,
        initial_body: &TokenStream,
    ) -> Option<TokenStream> {
        // Preserve the established entry and its exact expansion when the
        // selected constructor declares no method-level generic parameters.
        if self.entry_generics.params.is_empty() {
            return None;
        }
        let owner = &self.target_ty;
        let (owner_impl, _, owner_where) = self.implementation.split_for_impl();
        let mut generics = self.entry_generics.clone();
        generics.where_clause = base_generics.where_clause.clone();
        move_entry_bounds(&mut generics);
        let (method_impl, _, method_where) = generics.split_for_impl();
        let docs = &self.docs;
        let entry_doc = format!(
            "Starts building {}. Omitted defaults are evaluated only when build is called.",
            name.unraw()
        );
        Some(quote! {
            impl #owner_impl #owner #owner_where {
                #[doc = #entry_doc]
                #(#docs)*
                #[must_use]
                #vis fn builder #method_impl () -> #initial_builder #method_where {
                    #initial_body
                }
            }
        })
    }
}

fn move_entry_bounds(generics: &mut Generics) {
    let mut predicates: Vec<syn::WherePredicate> = Vec::new();
    for parameter in &mut generics.params {
        match parameter {
            GenericParam::Type(parameter) if !parameter.bounds.is_empty() => {
                let name = &parameter.ident;
                let bounds = std::mem::take(&mut parameter.bounds);
                parameter.colon_token = None;
                predicates.push(parse_quote!(#name: #bounds));
            }
            GenericParam::Lifetime(parameter) if !parameter.bounds.is_empty() => {
                let lifetime = &parameter.lifetime;
                let bounds = std::mem::take(&mut parameter.bounds);
                parameter.colon_token = None;
                predicates.push(parse_quote!(#lifetime: #bounds));
            }
            _ => {}
        }
    }
    // Generated input requirements share one bound location with the authored
    // method constraints. The callable constructor itself remains unchanged.
    generics.make_where_clause().predicates.extend(predicates);
}
