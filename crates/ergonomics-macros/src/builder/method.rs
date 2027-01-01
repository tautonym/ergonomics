//! A receiver is an already-supplied input, retained by every state transition.

use super::*;

pub(crate) struct MethodTarget {
    pub owner: Type,
    pub implementation: Generics,
    pub entry_generics: Generics,
    pub receiver: syn::Receiver,
    pub method: ExprPath,
    pub builder_name: Ident,
    pub entry_name: Ident,
    pub return_ty: Type,
    pub is_async: bool,
    pub docs: Vec<Attribute>,
    pub entry_attrs: Vec<Attribute>,
    pub finish_attrs: Vec<Attribute>,
}

impl MethodTarget {
    pub(super) fn entry(
        &self,
        vis: &Visibility,
        base_generics: &Generics,
        initial_builder: &TokenStream,
        initial_body: &TokenStream,
    ) -> TokenStream {
        let owner = &self.owner;
        let (owner_impl, _, owner_where) = self.implementation.split_for_impl();
        let mut generics = self.entry_generics.clone();
        generics.where_clause = base_generics.where_clause.clone();
        let (method_impl, _, method_where) = generics.split_for_impl();
        let name = &self.entry_name;
        let receiver = &self.receiver;
        let docs = &self.docs;
        let attrs = &self.entry_attrs;
        quote! {
            impl #owner_impl #owner #owner_where {
                #[doc = "Starts a named method call, retaining the receiver until completion or drop."]
                #(#docs)*
                #(#attrs)*
                #[must_use]
                #[allow(non_snake_case, clippy::needless_lifetimes)]
                #vis fn #name #method_impl (#receiver) -> #initial_builder #method_where {
                    #initial_body
                }
            }
        }
    }
}
