//! Normalize inputs and coordinate state transitions and finalization.

use super::*;

pub(super) fn expand_inner(mut input: DeriveInput, target: Target) -> syn::Result<TokenStream> {
    validate_container(&input)?;

    let name = input.ident.clone();
    let vis = input.vis.clone();
    let original_generics = input.generics.clone();
    let (_, original_args, _) = original_generics.split_for_impl();
    let target = ResolvedTarget::new(target, parse_quote!(#name #original_args));
    let is_function = target.function.is_some();
    let is_constructor = target.constructor.is_some();
    let is_method = target.method.is_some();
    let callable = if is_method {
        Some(opaque::Callable::Method)
    } else if is_function {
        Some(opaque::Callable::Function)
    } else if is_constructor {
        Some(opaque::Callable::Constructor)
    } else {
        None
    };
    let target_ty = target.owner;
    let finish_name = if is_function || is_method {
        "call"
    } else {
        "build"
    };
    let self_target = (!is_function).then(|| target_ty.clone());
    let mut normalizer = NormalizeSelf::new(self_target.clone());
    normalizer.visit_generics_mut(&mut input.generics);

    let raw_fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    &input,
                    "Builder currently supports structs with named fields",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new_spanned(
                &input,
                "Builder currently supports structs with named fields",
            ));
        }
    };

    let mut fields = Vec::with_capacity(raw_fields.len());
    let mut errors = None;
    for field in raw_fields {
        match parse_field(field, &mut normalizer, callable) {
            Ok(field) => fields.push(field),
            Err(error) => combine_error(&mut errors, error),
        }
    }
    normalizer.finish()?;
    if let Some(error) = errors {
        return Err(error);
    }
    validate_method_names(&fields, finish_name)?;

    let mut return_ty = target.return_ty;
    let mut constructor = target.invocation;
    let function_target = target.function;
    let constructor_target = target.constructor;
    let method_target = target.method;
    let mut normalizer = NormalizeSelf::new(self_target);
    normalizer.visit_type_mut(&mut return_ty);
    if let Some(constructor) = &mut constructor {
        normalizer.visit_expr_path_mut(constructor);
    }
    normalizer.finish()?;
    // An additional generic slot can be captured by an opaque return even when
    // the original required field's borrow is absent from the output. Preserve
    // the exact-Set finalizer for such signatures rather than widen capture to
    // improve an error message. Opaque type macros are conservative too.
    let diagnose_required = !output_is_opaque(&return_ty);

    let builder_name = method_target
        .as_ref()
        .map(|value| value.builder_name.clone())
        .unwrap_or_else(|| {
            function_target.as_ref().map_or_else(
                || format_ident!("{}Builder", name.unraw(), span = name.span()),
                |function| function.builder_name.clone(),
            )
        });
    let cfgs = input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
        .collect::<Vec<_>>();

    // A constructed field must be Sized. This bound is placed on the actual
    // field type, so a borrowed or pointer field can still contain T: ?Sized.
    let mut base_generics = input.generics.clone();
    add_field_bounds(&mut base_generics, &fields);
    if is_constructor {
        // A constructor finishes with its owner by value. Other inherent
        // operations remain in the preserved original impl, with their own
        // requirements; this condition belongs only to construction.
        base_generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#target_ty: ::core::marker::Sized));
    }

    let mut used_names = generic_names(&base_generics);
    for field in &fields {
        used_names.insert(field.ident.unraw().to_string());
    }
    opaque::prepare(
        &mut fields,
        &mut used_names,
        quote!(#input #target_ty #return_ty),
    );
    // The helper is also referenced from generic impls. Give it a fresh name
    // so a user type parameter cannot hide the module containing our states.
    let helper_prefix = if is_method {
        "__ergonomics_method_builder"
    } else if is_function {
        "__ergonomics_function"
    } else {
        "__ergonomics_builder"
    };
    let helper = fresh_ident(
        &format!("{helper_prefix}_{}", name.unraw()),
        &mut used_names,
    );
    let state_name = fresh_ident("__ErgonomicsState", &mut used_names);
    let state_names = fields
        .iter()
        .enumerate()
        .map(|(index, _)| fresh_ident(&format!("__ErgonomicsSlot{index}"), &mut used_names))
        .collect::<Vec<_>>();
    let value_names = fields
        .iter()
        .enumerate()
        .map(|(index, _)| fresh_ident(&format!("__ergonomics_value{index}"), &mut used_names))
        .collect::<Vec<_>>();
    let slot_names = fields
        .iter()
        .enumerate()
        .map(|(index, _)| fresh_ident(&format!("__ergonomics_slot{index}"), &mut used_names))
        .collect::<Vec<_>>();
    let argument_name = fresh_ident("__ergonomics_input", &mut used_names);
    let is_async = function_target
        .as_ref()
        .is_some_and(|target| target.is_async)
        || method_target.as_ref().is_some_and(|target| target.is_async);
    let finish = if let Some(constructor) = constructor {
        if is_async {
            quote!(#constructor(#(#value_names),*).await)
        } else {
            quote!(#constructor(#(#value_names),*))
        }
    } else {
        let names = fields.iter().map(|field| &field.ident);
        quote!(#name { #(#names: #value_names),* })
    };

    let finish = match &constructor_target {
        Some(target) => target.finish(finish),
        None => finish,
    };
    let original_arguments = constructor_target
        .as_ref()
        .and_then(|target| target.arguments(&input.generics))
        .unwrap_or_else(|| generic_arguments(&input.generics));
    let field_markers = fields.iter().map(field_marker).collect::<Vec<_>>();
    let missing_states = field_markers
        .iter()
        .enumerate()
        .map(|(index, marker)| {
            if is_method && index == 0 {
                let ty = &fields[0].ty;
                quote!(#helper::Set<#ty>)
            } else {
                quote!(#helper::Missing<#helper::#marker>)
            }
        })
        .collect::<Vec<_>>();
    let initial_state = tuple(&missing_states);
    let missing_values = field_markers.iter().enumerate().map(|(index, marker)| {
        if is_method && index == 0 {
            quote!(#helper::Set(self))
        } else {
            quote!(#helper::Missing::<#helper::#marker>(::core::marker::PhantomData))
        }
    });
    let initial_value = quote!((#(#missing_values,)*));
    let initial_builder = builder_type(&builder_name, &original_arguments, &initial_state);

    let mut builder_generics = base_generics.clone();
    builder_generics
        .params
        .push(parse_quote!(#state_name = #initial_state));
    let marker_ty = if is_function || is_method {
        function_marker(&input.generics, &fields)
    } else if is_constructor {
        // The original impl may declare a lifetime used only by constructor
        // inputs, not by the owner. Mention all inputs and generic parameters
        // to retain their well-formedness without claiming to own omitted
        // values or the future result. Real values live in their state slots.
        let inputs = function_marker(&input.generics, &fields);
        quote!((#target_ty, #inputs))
    } else {
        quote!(#target_ty)
    };

    let setters = fields
        .iter()
        .enumerate()
        .filter(|(index, _)| !is_method || *index != 0)
        .map(|(index, field)| {
            let setter = setter_impl(
                &builder_name,
                &helper,
                &vis,
                &base_generics,
                &original_arguments,
                &fields,
                &state_names,
                &slot_names,
                &argument_name,
                index,
                field,
            );
            quote! {
                #(#cfgs)*
                #setter
            }
        })
        .collect::<Vec<_>>();

    let finalizer = build_impl(
        &builder_name,
        &helper,
        &vis,
        &base_generics,
        &original_arguments,
        &fields,
        &state_names,
        &slot_names,
        &value_names,
        &return_ty,
        &finish,
        finish_name,
        is_async,
        diagnose_required,
        if let Some(method) = &method_target {
            let attrs = &method.finish_attrs;
            quote!(#(#attrs)*)
        } else if let Some(function) = &function_target {
            let attrs = &function.finish_attrs;
            quote!(#(#attrs)*)
        } else if let Some(constructor) = &constructor_target {
            let attrs = &constructor.finish_attrs;
            let must_use = (!attrs.iter().any(|attr| attr.path().is_ident("must_use")))
                .then(|| quote!(#[must_use]));
            quote!(#must_use #(#attrs)*)
        } else {
            quote!(#[must_use])
        },
    );

    Ok(Surface {
        name: &name,
        vis: &vis,
        target_ty: &target_ty,
        builder_name: &builder_name,
        helper: &helper,
        cfgs: &cfgs,
        base_generics: &base_generics,
        builder_generics: &builder_generics,
        state_name: &state_name,
        marker_ty: &marker_ty,
        initial_builder: &initial_builder,
        initial_value: &initial_value,
        fields: &fields,
        field_markers: &field_markers,
        function_target: function_target.as_deref(),
        constructor_target: constructor_target.as_deref(),
        method_target: method_target.as_deref(),
        finish_name,
        is_async,
        diagnose_required,
        setters: &setters,
        finalizer: &finalizer,
    }
    .emit())
}
