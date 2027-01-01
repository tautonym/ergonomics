use super::*;

pub(super) struct Bounds<'a> {
    input: &'a DeriveInput,
    seen: HashSet<(String, FormatTrait)>,
    pub(super) predicates: Vec<WherePredicate>,
}

impl<'a> Bounds<'a> {
    pub(super) fn new(input: &'a DeriveInput) -> Self {
        Self {
            input,
            seen: HashSet::new(),
            predicates: Vec::new(),
        }
    }

    pub(super) fn require(&mut self, ty: &Type, format_trait: FormatTrait) {
        // A predicate such as Box<Self>: Display would require this very impl
        // before it could be selected. Recursive fields are checked normally
        // inside the impl, where its Display implementation is in scope.
        if format_trait == FormatTrait::Display && contains_owner(ty, self.input) {
            return;
        }
        if !self
            .seen
            .insert((ty.to_token_stream().to_string(), format_trait))
        {
            return;
        }
        let path = format_trait.path();
        let predicate = if format_trait == FormatTrait::Pointer {
            // Pointer arguments keep the field's own type to preserve address
            // semantics. format_args requires that value type to be Sized.
            ::syn::parse_quote_spanned!(ty.span()=> #ty: #path + ::core::marker::Sized)
        } else {
            ::syn::parse_quote_spanned!(ty.span()=> #ty: #path)
        };
        self.predicates.push(predicate);
    }
}

pub(super) fn contains_owner(ty: &Type, input: &DeriveInput) -> bool {
    struct Finder<'a> {
        owner: &'a Ident,
        owner_is_generic: bool,
        found: bool,
    }
    impl VisitMut for Finder<'_> {
        fn visit_type_path_mut(&mut self, node: &mut syn::TypePath) {
            // Associated projections keep their precise bounds; a Self in a
            // projection's qualifier is not itself the formatted field type.
            if node.qself.is_some() {
                return;
            }
            if node.path.segments.len() == 1 {
                let segment = &node.path.segments[0];
                if segment.ident == "Self"
                    || (!self.owner_is_generic && segment.ident == *self.owner)
                {
                    self.found = true;
                    return;
                }
            }
            syn::visit_mut::visit_type_path_mut(self, node);
        }
    }
    let mut finder = Finder {
        owner: &input.ident,
        owner_is_generic: input
            .generics
            .type_params()
            .any(|parameter| parameter.ident == input.ident),
        found: false,
    };
    finder.visit_type_mut(&mut ty.clone());
    finder.found
}

pub(super) struct Names {
    used: HashSet<String>,
}

impl Names {
    pub(super) fn new(input: &DeriveInput) -> Self {
        fn collect(stream: TokenStream, used: &mut HashSet<String>) {
            for token in stream {
                match token {
                    TokenTree::Ident(ident) => {
                        used.insert(ident.unraw().to_string());
                    }
                    TokenTree::Group(group) => collect(group.stream(), used),
                    _ => {}
                }
            }
        }
        let mut used = HashSet::new();
        collect(input.to_token_stream(), &mut used);
        Self { used }
    }

    pub(super) fn fresh(&mut self, prefix: &str) -> Ident {
        let mut index = 0;
        loop {
            let name = format!("{prefix}{index}");
            if self.used.insert(name.clone()) {
                return Ident::new(&name, Span::mixed_site());
            }
            index += 1;
        }
    }
}
