//! Checked replacement validates the accepted input before ordinary assignment.

use proc_macro2::TokenTree;

use super::*;

pub(super) fn method(
    input: &DeriveInput,
    field: &Field,
    name: &Ident,
    value_type: &Type,
    options: &Options,
) -> TokenStream {
    let value = fresh_binding(input, "__ergonomics_with_value");
    let error = fresh_binding(input, "__ergonomics_with_error");
    let validate = options
        .validate
        .as_ref()
        .or(options.validate_with_owner.as_ref())
        .expect("checked selection");
    let validation = if options.validate_with_owner.is_some() {
        quote!(#validate(&self, &#value))
    } else {
        quote!(#validate(&#value))
    };
    let error_type = options.error.as_ref().expect("paired validation error");
    let field_name = field.ident.as_ref().expect("named field");
    let visibility = &input.vis;
    let parameter_type = if options.into.is_some() {
        quote!(impl ::core::convert::Into<#value_type>)
    } else {
        quote!(#value_type)
    };
    let conversion = options.into.map(|_| {
        quote! {
            let #value: #value_type = ::core::convert::Into::into(#value);
        }
    });
    let replacement = if options.some.is_some() {
        quote!(::core::option::Option::Some(#value))
    } else {
        quote!(#value)
    };
    let field_docs = field
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"));
    let mut generated_doc = format!(
        "Validates the input and returns this value with `{}` replaced.\n\nConsumes `self` on success and failure. Any selected Into conversion runs once before the validator; `some` validates the inner input before wrapping it. Assignment happens only after Ok(()). Errors and panics drop owned inputs normally; validator effects are not rolled back.",
        field_name.unraw(),
    );
    if options.validate_with_owner.is_some() {
        generated_doc.push_str("\n\nThe validator borrows the current owner and accepted input after conversion and before replacement; it sees the old field value.");
    }
    quote! {
        #(#field_docs)*
        #[doc = #generated_doc]
        #[must_use = "this method returns the updated value or a validation error"]
        #visibility fn #name(mut self, #value: #parameter_type)
            -> ::core::result::Result<Self, #error_type>
        {
            #conversion
            match #validation {
                ::core::result::Result::Ok(()) => {},
                ::core::result::Result::Err(#error) => {
                    return ::core::result::Result::Err(#error);
                }
            }
            self.#field_name = #replacement;
            ::core::result::Result::Ok(self)
        }
    }
}

fn fresh_binding(input: &DeriveInput, stem: &str) -> Ident {
    fn collect(tokens: TokenStream, names: &mut HashSet<String>) {
        for token in tokens {
            match token {
                TokenTree::Ident(name) => {
                    names.insert(name.unraw().to_string());
                }
                TokenTree::Group(group) => collect(group.stream(), names),
                _ => {}
            }
        }
    }
    let mut names = HashSet::new();
    collect(quote!(#input), &mut names);
    let mut name = stem.to_owned();
    let mut index = 0;
    while names.contains(&name) {
        name = format!("{stem}_{index}");
        index += 1;
    }
    Ident::new(&name, Span::mixed_site())
}
