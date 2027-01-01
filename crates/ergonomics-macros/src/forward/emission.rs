//! Generate one field read without discovering types or changing signatures.

use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::{parse_quote, ImplItemFn};

use super::declaration::{Declaration, Selected};
use super::options::{Mode, Options};

pub(super) fn method(selected: Selected, options: &Options) -> ImplItemFn {
    let Selected {
        declaration,
        field,
        by_value,
    } = selected;
    let Declaration {
        attrs,
        visibility,
        mut signature,
    } = declaration;
    let members = &options.fields;
    let access = quote!(self #(.#members)* .#field);
    let block = match options.mode {
        Mode::Borrow => parse_quote!({ &#access }),
        Mode::Copy => {
            if by_value {
                signature
                    .generics
                    .make_where_clause()
                    .predicates
                    .push(parse_quote!(Self: ::core::marker::Copy));
            }
            // The untyped local fixes the actual field type before the return
            // can coerce it. Check Copy by borrowing that aligned local, not
            // the source field, which may be packed. Evaluate the path once.
            let check = format_ident!(
                "__ergonomics_forward_require_copy",
                span = Span::mixed_site()
            );
            let field_ty = format_ident!("__ErgonomicsForwardField", span = Span::mixed_site());
            let field = format_ident!("__ergonomics_forward_field", span = Span::mixed_site());
            parse_quote!({
                const fn #check<#field_ty: ::core::marker::Copy>(_: &#field_ty) {}
                let #field = #access;
                #check(&#field);
                #field
            })
        }
    };
    ImplItemFn {
        attrs,
        vis: visibility,
        defaultness: None,
        sig: signature,
        block,
    }
}
