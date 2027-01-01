//! Emit the state support, builder declaration, and entry point together.

use super::*;

pub(super) struct Surface<'a> {
    pub(super) name: &'a Ident,
    pub(super) vis: &'a Visibility,
    pub(super) target_ty: &'a Type,
    pub(super) builder_name: &'a Ident,
    pub(super) helper: &'a Ident,
    pub(super) cfgs: &'a [&'a Attribute],
    pub(super) base_generics: &'a Generics,
    pub(super) builder_generics: &'a Generics,
    pub(super) state_name: &'a Ident,
    pub(super) marker_ty: &'a TokenStream,
    pub(super) initial_builder: &'a TokenStream,
    pub(super) initial_value: &'a TokenStream,
    pub(super) fields: &'a [InputField],
    pub(super) field_markers: &'a [Ident],
    pub(super) function_target: Option<&'a FunctionTarget>,
    pub(super) constructor_target: Option<&'a ConstructorTarget>,
    pub(super) method_target: Option<&'a MethodTarget>,
    pub(super) finish_name: &'a str,
    pub(super) is_async: bool,
    pub(super) diagnose_required: bool,
    pub(super) setters: &'a [TokenStream],
    pub(super) finalizer: &'a TokenStream,
}

impl Surface<'_> {
    pub(super) fn emit(self) -> TokenStream {
        let Self {
            name,
            vis,
            target_ty,
            builder_name,
            helper,
            cfgs,
            base_generics,
            builder_generics,
            state_name,
            marker_ty,
            initial_builder,
            initial_value,
            fields,
            field_markers,
            function_target,
            constructor_target,
            method_target,
            finish_name,
            is_async,
            diagnose_required,
            setters,
            finalizer,
        } = self;
        let builder_where = &builder_generics.where_clause;
        let (base_impl, _, base_where) = base_generics.split_for_impl();

        let builder_doc = format!(
            "A consuming builder for {}. Inputs can be assigned once; {} can be called when all required inputs have been supplied.",
            name.unraw(), finish_name
        );
        let must_use = format!(
            "finish the builder with {finish_name}(){}",
            if is_async {
                " and await the returned future"
            } else {
                ""
            },
        );
        let initial_body = quote! {
            #builder_name {
                __ergonomics_state: #initial_value,
                __ergonomics_marker: ::core::marker::PhantomData,
            }
        };
        let entry = if let Some(method) = method_target {
            method.entry(vis, base_generics, initial_builder, &initial_body)
        } else if let Some(function) = &function_target {
            let entry_name = &function.entry_name;
            let docs = &function.docs;
            let entry_doc = if is_async {
                "Starts a named call. Omitted defaults run when the call() future is first polled."
            } else {
                "Starts a named call. Omitted defaults run only when call() is invoked."
            };
            quote! {
                #(#cfgs)*
                #[doc = #entry_doc]
                #(#docs)*
                #[must_use]
                #[allow(non_snake_case)]
                #vis fn #entry_name #base_impl () -> #initial_builder #base_where {
                    #initial_body
                }
            }
        } else if let Some(entry) = constructor_target.and_then(|constructor| {
            constructor.entry(name, vis, base_generics, initial_builder, &initial_body)
        }) {
            entry
        } else {
            let docs = constructor_target
                .as_ref()
                .map(|constructor| &constructor.docs)
                .into_iter()
                .flatten();
            let entry_doc = format!(
                "Starts building {}. Omitted defaults are evaluated only when build is called.",
                name.unraw()
            );
            quote! {
                #(#cfgs)*
                impl #base_impl #target_ty #base_where {
                    #[doc = #entry_doc]
                    #(#docs)*
                    #[must_use]
                    #vis fn builder() -> #initial_builder {
                        #initial_body
                    }
                }
            }
        };
        // The compiler's diagnostic tool namespace requires the tool prelude.
        // Method builders retain field-named obligations without that optional
        // presentation attribute, including in no_implicit_prelude consumers.
        let required_support = diagnose_required
            .then(|| required_support(fields, name, finish_name, method_target.is_none()));

        quote! {
            #(#cfgs)*
            #[doc(hidden)]
            #[allow(non_snake_case, non_camel_case_types, dead_code)]
            #vis mod #helper {
                #(pub struct #field_markers;)*
                pub struct Missing<Field>(pub ::core::marker::PhantomData<fn() -> Field>);
                pub struct Set<T>(pub T);

                #required_support

                pub trait Resolve<T> {
                    fn resolve<F: ::core::ops::FnOnce() -> T>(self, fallback: F) -> T;
                }

                impl<T, Field> Resolve<T> for Missing<Field> {
                    fn resolve<F: ::core::ops::FnOnce() -> T>(self, fallback: F) -> T {
                        fallback()
                    }
                }

                impl<T> Resolve<T> for Set<T> {
                    fn resolve<F: ::core::ops::FnOnce() -> T>(self, _fallback: F) -> T {
                        self.0
                    }
                }

                pub trait ResolveDefault<T> {
                    fn resolve_default(self) -> T;
                }

                impl<T: ::core::default::Default, Field> ResolveDefault<T> for Missing<Field> {
                    fn resolve_default(self) -> T {
                        <T as ::core::default::Default>::default()
                    }
                }

                impl<T> ResolveDefault<T> for Set<T> {
                    fn resolve_default(self) -> T {
                        self.0
                    }
                }
            }

            #(#cfgs)*
            #[doc = #builder_doc]
            #[must_use = #must_use]
            #[allow(non_camel_case_types)]
            #vis struct #builder_name #builder_generics #builder_where {
                __ergonomics_state: #state_name,
                __ergonomics_marker: ::core::marker::PhantomData<fn() -> #marker_ty>,
            }

            #entry

            #(#setters)*

            #(#cfgs)*
            #finalizer
        }
    }
}
