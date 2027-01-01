struct View<'data>(&'data str);

#[ergonomics::method]
fn raw_declaration<'r#data>(owner: View<'data>) -> &'data str {
    owner.0
}

#[ergonomics::method]
fn raw_argument<'data>(owner: View<'r#data>) -> &'r#data str {
    owner.0
}

#[test]
fn raw_and_ordinary_owner_lifetimes_name_the_same_parameter() {
    let data = String::from("borrowed");
    let from_raw_declaration = View(&data).raw_declaration();
    let from_raw_argument = View(&data).raw_argument();
    assert!(std::ptr::eq(from_raw_declaration, data.as_str()));
    assert!(std::ptr::eq(from_raw_argument, data.as_str()));
    assert!(std::ptr::eq(
        raw_declaration(View(&data)),
        from_raw_declaration
    ));
    assert!(std::ptr::eq(raw_argument(View(&data)), from_raw_argument));
}

struct Owner<T>(T);

#[ergonomics::method]
fn project<'r#call, T: 'call>(owner: &'call Owner<T>) -> &'call T {
    &owner.0
}

#[ergonomics::method]
fn reverse_project<'call, T>(owner: &'r#call Owner<T>) -> &'r#call T
where
    T: 'r#call,
{
    &owner.0
}

#[test]
fn raw_receiver_lifetime_bounds_accept_borrowed_non_static_values() {
    let data = String::from("non-static");
    let owner = Owner(data.as_str());
    assert!(std::ptr::eq(owner.project(), &owner.0));
    assert!(std::ptr::eq(owner.reverse_project(), &owner.0));
    assert!(std::ptr::eq(project(&owner), owner.project()));
    assert!(std::ptr::eq(
        reverse_project(&owner),
        owner.reverse_project()
    ));
}

#[ergonomics::method]
fn narrow<'r#data: 'call, 'r#call>(
    owner: View<'data>,
    label: &'call str,
) -> (&'call str, &'call str) {
    (owner.0, label)
}

#[ergonomics::method]
fn reverse_narrow<'data, 'call>(
    owner: View<'r#data>,
    label: &'r#call str,
) -> (&'r#call str, &'r#call str)
where
    'r#data: 'r#call,
{
    (owner.0, label)
}

#[test]
fn raw_owner_lifetime_cross_bounds_keep_the_shorter_method_scope() {
    let data = String::from("retained");
    {
        let label = String::from("short");
        let method = View(&data).narrow(&label);
        let direct = narrow(View(&data), &label);
        assert!(std::ptr::eq(method.0, direct.0));
        assert!(std::ptr::eq(method.1, direct.1));
        let reverse = View(&data).reverse_narrow(&label);
        let reverse_direct = reverse_narrow(View(&data), &label);
        assert!(std::ptr::eq(reverse.0, reverse_direct.0));
        assert!(std::ptr::eq(reverse.1, reverse_direct.1));
    }
    assert_eq!(data, "retained");
}
