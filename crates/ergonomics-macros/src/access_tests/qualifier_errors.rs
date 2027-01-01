use super::expansion;

#[test]
fn const_and_receiver_options_reject_unsupported_operations() {
    for (options, message) in [
        (
            "clone, const_fn",
            "`const_fn` requires an exact borrow or `copy` getter",
        ),
        (
            "const_fn, clone",
            "`const_fn` requires an exact borrow or `copy` getter",
        ),
        (
            "deref, const_fn",
            "`const_fn` requires an exact borrow or `copy` getter",
        ),
        (
            "const_fn, deref",
            "`const_fn` requires an exact borrow or `copy` getter",
        ),
        (
            "receiver = self",
            "`receiver = self` requires a `copy` getter",
        ),
        (
            "const_fn, receiver = self",
            "`receiver = self` requires a `copy` getter",
        ),
        (
            "clone, receiver = self",
            "`receiver = self` requires a `copy` getter",
        ),
        (
            "deref, receiver = self",
            "`receiver = self` requires a `copy` getter",
        ),
    ] {
        let source = format!("struct Value {{ #[get({options})] value: u8 }}");
        let error = expansion(&source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn new_options_diagnose_duplicates_and_flag_values() {
    for (options, message) in [
        ("const_fn, const_fn", "duplicate get `const_fn` option"),
        (
            "copy, receiver = self, receiver = self",
            "duplicate get `receiver` option",
        ),
        ("const_fn = true", "`const_fn` is a flag and takes no value"),
        ("const_fn()", "`const_fn` is a flag and takes no value"),
        ("const_fn(true)", "`const_fn` is a flag and takes no value"),
        ("copy, receiver", "expected `receiver = self`"),
        ("copy, receiver(self)", "expected `receiver = self`"),
        ("const", "unknown get option"),
    ] {
        let source = format!("struct Value {{ #[get({options})] value: u8 }}");
        let error = expansion(&source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn receiver_value_is_exact_rust_self_syntax() {
    for receiver in [
        "&self",
        "Self",
        "\"self\"",
        "true",
        "mut self",
        "self.field",
        "self()",
        "self::field",
    ] {
        let source = format!("struct Value {{ #[get(copy, receiver = {receiver})] value: u8 }}");
        let error = expansion(&source).unwrap_err().to_string();
        assert!(
            error.contains("get `receiver` must be `self`; omit it for `&self`"),
            "{source}: {error}"
        );
    }
}

#[test]
fn qualifiers_do_not_extend_consuming_projections() {
    for options in ["const_fn", "receiver = self"] {
        let source = format!("struct Value {{ #[into({options})] value: u8 }}");
        let error = expansion(&source).unwrap_err().to_string();
        assert!(error.contains("unknown into option; expected `name`"));
    }
}
