use super::inherent;

pub(super) fn constant<'a>(file: &'a syn::File, name: &str) -> &'a syn::ImplItemConst {
    inherent(file)
        .items
        .iter()
        .find_map(|item| match item {
            syn::ImplItem::Const(item) if item.ident == name => Some(item),
            _ => None,
        })
        .expect("selected catalog constant")
}

pub(super) fn method<'a>(file: &'a syn::File, name: &str) -> &'a syn::ImplItemFn {
    inherent(file)
        .items
        .iter()
        .find_map(|item| match item {
            syn::ImplItem::Fn(item) if item.sig.ident == name => Some(item),
            _ => None,
        })
        .expect("selected catalog method")
}

pub(super) fn matched(method: &syn::ImplItemFn) -> &syn::ExprMatch {
    match &method.block.stmts[0] {
        syn::Stmt::Expr(syn::Expr::Match(expression), _) => expression,
        _ => panic!("direct match expression"),
    }
}
