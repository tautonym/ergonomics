//! Add an inherent dot-call API while retaining an ordinary module-level function.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, FnArg, GenericParam, Item, ItemFn, Pat, ReturnType};

mod attributes;
mod emission;
mod generics;
mod options;
mod receiver;
mod signature;

use attributes::{check_attributes, AttributeSite};
use options::Options;
use receiver::Receiver;
use signature::SignatureTypes;

pub(crate) fn expand(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    let options: Options = syn::parse2(args)?;
    let mut function = match syn::parse2::<Item>(input)? {
        Item::Fn(function) => function,
        item => {
            return Err(Error::new_spanned(
                item,
                "#[ergonomics::method] expects a module-level free function",
            ));
        }
    };
    check_function(&mut function)?;
    let Some(FnArg::Typed(first)) = function.sig.inputs.first() else {
        return Err(Error::new_spanned(
            &function.sig,
            "method requires a first named parameter of type Owner, &Owner, or &mut Owner",
        ));
    };
    let mut receiver = Receiver::select(first, &function.sig.generics)?;
    let partition = generics::Partition::select(&mut receiver, &function.sig)?;
    let implementation = emission::implementation(&function, &receiver, &partition, options.name);
    Ok(quote! {
        #function
        #implementation
    })
}

fn check_function(function: &mut ItemFn) -> syn::Result<()> {
    let signature = &mut function.sig;
    if signature.unsafety.is_some() || signature.abi.is_some() || signature.variadic.is_some() {
        return Err(Error::new_spanned(
            signature,
            "method requires a safe Rust function; unsafe, extern, and variadic functions are unsupported",
        ));
    }
    check_attributes(&function.attrs, AttributeSite::Function)?;
    if signature.asyncness.is_some() {
        attributes::check_async_attributes(&function.attrs)?;
    }
    for parameter in &signature.generics.params {
        let attrs = match parameter {
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        check_attributes(attrs, AttributeSite::Parameter)?;
    }
    SignatureTypes::generics(&mut signature.generics)?;
    for argument in &mut signature.inputs {
        let FnArg::Typed(argument) = argument else {
            return Err(Error::new_spanned(
                argument,
                "method inputs use named function parameters, not a self receiver",
            ));
        };
        check_attributes(&argument.attrs, AttributeSite::Parameter)?;
        let Pat::Ident(binding) = argument.pat.as_ref() else {
            return Err(parameter_error(&argument.pat));
        };
        if binding.by_ref.is_some() || binding.subpat.is_some() {
            return Err(parameter_error(&argument.pat));
        }
        SignatureTypes::input(&mut argument.ty)?;
    }
    if let ReturnType::Type(_, output) = &mut signature.output {
        SignatureTypes::output(output)?;
    }
    Ok(())
}

fn parameter_error(pattern: &Pat) -> Error {
    Error::new_spanned(
        pattern,
        "method parameters require simple named bindings; mut is supported but ref and destructuring are not",
    )
}

#[cfg(test)]
#[path = "method_tests.rs"]
mod tests;
