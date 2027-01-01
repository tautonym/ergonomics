//! A member path and one explicit reading policy; no expressions or calls.

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Error, Expr, Ident, Member, Token};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Borrow,
    Copy,
}

pub(super) struct Options {
    pub fields: Vec<Member>,
    pub mode: Mode,
}

impl Parse for Options {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut fields = None;
        let mut mode = None;
        while !input.is_empty() {
            let option: Ident = input.parse()?;
            if option == "fields" {
                if fields.is_some() {
                    return Err(Error::new_spanned(
                        option,
                        "duplicate forward `fields` option",
                    ));
                }
                input.parse::<Token![=]>()?;
                fields = Some(member_chain(input)?);
            } else if option == "copy" || option == "borrow" {
                if !input.is_empty() && !input.peek(Token![,]) {
                    return Err(Error::new_spanned(&option, format!("`{option}` is a flag")));
                }
                let selected = if option == "copy" {
                    Mode::Copy
                } else {
                    Mode::Borrow
                };
                if let Some(previous) = mode {
                    let message = if previous == selected {
                        format!("duplicate forward mode `{option}`")
                    } else {
                        "forward modes cannot be combined; choose `borrow` or `copy`".into()
                    };
                    return Err(Error::new_spanned(option, message));
                }
                mode = Some(selected);
            } else {
                return Err(Error::new_spanned(
                    option,
                    "unknown forward option; expected `fields`, `borrow`, or `copy`",
                ));
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        let fields = fields.ok_or_else(|| {
            Error::new(
                Span::call_site(),
                "forward requires `fields = member` or a nested member chain",
            )
        })?;
        let mode = mode.ok_or_else(|| {
            Error::new(
                Span::call_site(),
                "forward requires an explicit `borrow` or `copy` mode",
            )
        })?;
        Ok(Self { fields, mode })
    }
}

fn member_chain(input: ParseStream<'_>) -> syn::Result<Vec<Member>> {
    let mut tokens = TokenStream::new();
    while !input.is_empty() && !input.peek(Token![,]) {
        tokens.extend([input.parse::<TokenTree>()?]);
    }
    let diagnostic = || {
        Error::new_spanned(
            &tokens,
            "forward `fields` must be a field member chain, such as `inner.config`; omit `self.`",
        )
    };
    // Rust can lex adjacent tuple indices as a floating literal. The expression
    // parser already splits that spelling correctly in a field-access context.
    let mut expression: Expr = syn::parse2(quote!(self.#tokens)).map_err(|_| diagnostic())?;
    let mut members = Vec::new();
    loop {
        match expression {
            Expr::Field(field) => {
                if let Member::Named(name) = &field.member {
                    if name == "self" || name == "Self" || name == "super" || name == "crate" {
                        return Err(diagnostic());
                    }
                }
                members.push(field.member);
                expression = *field.base;
            }
            Expr::Path(path) if path.qself.is_none() && path.path.is_ident("self") => break,
            _ => return Err(diagnostic()),
        }
    }
    if members.is_empty() {
        return Err(diagnostic());
    }
    members.reverse();
    Ok(members)
}

pub(super) fn member(input: ParseStream<'_>) -> syn::Result<Member> {
    let member: Member = input.parse().map_err(|_| {
        input.error("expected a field name or tuple index; omit `self.` from the field path")
    })?;
    if let Member::Named(name) = &member {
        if name == "self" || name == "Self" || name == "super" || name == "crate" {
            return Err(Error::new_spanned(
                name,
                "expected a field name; omit `self.` from the field path",
            ));
        }
    }
    Ok(member)
}

pub(super) struct FieldAlias(pub Member);

impl Parse for FieldAlias {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let option: Ident = input.parse()?;
        if option != "field" {
            return Err(Error::new_spanned(
                option,
                "the method helper is #[forward(field = member)]",
            ));
        }
        input.parse::<Token![=]>()?;
        let selected = member(input)?;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        if !input.is_empty() {
            return Err(
                input.error("select exactly one leaf field with #[forward(field = member)]")
            );
        }
        Ok(Self(selected))
    }
}
