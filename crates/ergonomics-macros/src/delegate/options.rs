//! Explicit target members, called-method names, and authored projections.

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{parenthesized, Error, Expr, ExprPath, Ident, Member, Token};

pub(super) struct Options {
    pub target: Target,
}

pub(super) enum Target {
    Owner,
    Members(Vec<Member>),
}

impl Parse for Options {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut target = None;
        while !input.is_empty() {
            let option: Ident = input.parse()?;
            if option != "to" {
                return Err(Error::new_spanned(
                    option,
                    "unknown delegate option; expected `to = member` or `to = self`",
                ));
            }
            if target.is_some() {
                return Err(Error::new_spanned(option, "duplicate delegate `to` option"));
            }
            input.parse::<Token![=]>()?;
            target = Some(if input.peek(Token![self]) {
                input.parse::<Token![self]>()?;
                if !input.is_empty() && !input.peek(Token![,]) {
                    return Err(input.error(
                        "delegate `to` must be a field member chain without `self.`, or exactly `self`",
                    ));
                }
                Target::Owner
            } else {
                Target::Members(member_chain(input)?)
            });
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        let target = target.ok_or_else(|| {
            Error::new(
                Span::call_site(),
                "delegate requires `to = member`, a nested member chain, or `to = self`",
            )
        })?;
        Ok(Self { target })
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
            "delegate `to` must be a field member chain, such as `inner.client`; omit `self.`",
        )
    };
    // The expression parser handles adjacent tuple indices lexed as a float.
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

#[derive(Default)]
pub(super) struct MethodOptions {
    pub method: Option<Ident>,
    pub project: Option<ExprPath>,
    pub arguments: Option<Vec<Expr>>,
}

impl Parse for MethodOptions {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut options = Self::default();
        if input.is_empty() {
            return Err(input.error(
                "delegate method helper requires `method = name` or `project = path` or `args(...)`",
            ));
        }
        while !input.is_empty() {
            let option: Ident = input.parse()?;
            match option.to_string().as_str() {
                "method" => {
                    if options.method.is_some() {
                        return Err(Error::new_spanned(
                            option,
                            "duplicate delegate `method` option",
                        ));
                    }
                    input.parse::<Token![=]>()?;
                    let diagnostic = || {
                        input.error(
                            "delegate method override requires an identifier, not a path or string",
                        )
                    };
                    options.method = Some(input.parse::<Ident>().map_err(|_| diagnostic())?);
                    if !input.is_empty() && !input.peek(Token![,]) {
                        return Err(diagnostic());
                    }
                }
                "project" => {
                    if options.project.is_some() {
                        return Err(Error::new_spanned(
                            option,
                            "duplicate delegate `project` option",
                        ));
                    }
                    input.parse::<Token![=]>()?;
                    let diagnostic = || {
                        input.error(
                            "delegate project requires a function path, such as `Self::project_inner`",
                        )
                    };
                    options.project = Some(input.parse::<ExprPath>().map_err(|_| diagnostic())?);
                    if !input.is_empty() && !input.peek(Token![,]) {
                        return Err(diagnostic());
                    }
                }
                "args" => {
                    if options.arguments.is_some() {
                        return Err(Error::new_spanned(
                            option,
                            "duplicate delegate `args` option",
                        ));
                    }
                    let arguments;
                    parenthesized!(arguments in input);
                    options.arguments = Some(
                        arguments
                            .parse_terminated(Expr::parse, Token![,])?
                            .into_iter()
                            .collect(),
                    );
                }
                _ => {
                    return Err(Error::new_spanned(
                        option,
                        "unknown delegate method option; expected `method = name` or `project = path` or `args(...)`",
                    ));
                }
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(options)
    }
}
