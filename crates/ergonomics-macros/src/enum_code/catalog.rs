//! Opt-in owned variant catalogs and dense declaration-order positions.

use super::{fresh_binding, Code, DeriveInput, TokenStream};
use quote::quote;

pub(super) fn expand(input: &DeriveInput, codes: &[Code<'_>]) -> TokenStream {
    let visibility = &input.vis;
    let variants = codes
        .iter()
        .map(|code| &code.variant.ident)
        .collect::<Vec<_>>();
    let count = variants.len();
    let indices = (0..count).collect::<Vec<_>>();
    let index = fresh_binding(input, "__ergonomics_code_index");

    quote! {
        /// Number of unit variants, excluding input aliases.
        #visibility const COUNT: ::core::primitive::usize = #count;

        /// An owned array of every variant in declaration order.
        ///
        /// Values are constructed directly, without Clone or Copy requirements,
        /// and follow ordinary Rust move and drop rules.
        #visibility const ALL: [Self; #count] = [#(Self::#variants),*];

        /// Returns this variant's dense, zero-based position in declaration order.
        ///
        /// Positions are independent of numeric discriminants. Reordering variants
        /// changes their positions; canonical string codes keep their own contract.
        #[must_use = "this method returns the variant's declaration-order index"]
        #visibility const fn index(&self) -> ::core::primitive::usize {
            match self {
                #(Self::#variants => #indices,)*
            }
        }

        /// Constructs the variant at a declaration-order position, or returns None.
        ///
        /// An out-of-range position constructs no enum value.
        #[must_use = "handle the matching variant or the out-of-range index"]
        #visibility const fn from_index(
            #index: ::core::primitive::usize,
        ) -> ::core::option::Option<Self> {
            match #index {
                #(#indices => ::core::option::Option::Some(Self::#variants),)*
                _ => ::core::option::Option::None,
            }
        }
    }
}
