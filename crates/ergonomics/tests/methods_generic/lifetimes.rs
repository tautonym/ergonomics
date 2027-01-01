struct Borrowed<'data, T: ?Sized> {
    value: &'data T,
}

#[ergonomics::method]
fn data<'data, T: ?Sized>(owner: &Borrowed<'data, T>) -> &'data T {
    owner.value
}

#[ergonomics::method]
fn labelled<'data, 'call, T: ?Sized>(
    owner: &'call Borrowed<'data, T>,
    label: &'call str,
) -> (&'data T, &'call str) {
    (owner.value, label)
}

#[ergonomics::method]
fn into_data<'data, T: ?Sized>(owner: Borrowed<'data, T>) -> &'data T {
    owner.value
}

#[test]
fn output_can_outlive_the_receiver_borrow_and_owner_value() {
    let value = String::from("long-lived data");
    let method = {
        let owner = Borrowed {
            value: value.as_str(),
        };
        owner.data()
    };
    let direct = {
        let owner = Borrowed {
            value: value.as_str(),
        };
        data(&owner)
    };
    assert!(std::ptr::eq(method, direct));
    assert_eq!(method.as_ptr(), value.as_ptr());
}

#[test]
fn receiver_reference_lifetime_stays_independent_of_owner_data_lifetime() {
    let value = String::from("data");
    let owner = Borrowed {
        value: value.as_str(),
    };
    let result = {
        let temporary = String::from("label");
        let result = owner.labelled(&temporary);
        let direct = labelled(&owner, &temporary);
        assert!(std::ptr::eq(result.0, direct.0));
        assert!(std::ptr::eq(result.1, direct.1));
        result.0
    };
    assert_eq!(result.as_ptr(), value.as_ptr());
}

#[test]
fn consuming_borrowed_owner_returns_its_explicit_data_lifetime() {
    let value = String::from("owned handle");
    let method = Borrowed {
        value: value.as_str(),
    }
    .into_data();
    let direct = into_data(Borrowed {
        value: value.as_str(),
    });
    assert!(std::ptr::eq(method, direct));
    assert_eq!(method.as_ptr(), value.as_ptr());
}

#[ergonomics::method]
fn shorten<'data: 'call, 'call, T: ?Sized + 'data>(
    owner: Borrowed<'data, T>,
    label: &'call str,
) -> (&'call T, &'call str) {
    (owner.value, label)
}

#[ergonomics::method]
fn where_shorten<'data, 'call, T>(
    owner: Borrowed<'data, T>,
    label: &'call str,
) -> (&'call T, &'call str)
where
    'data: 'call,
    T: ?Sized + 'data,
{
    (owner.value, label)
}

#[test]
fn inline_lifetime_bounds_can_depend_on_a_method_lifetime() {
    let value = String::from("data");
    let label = String::from("short");
    let method = Borrowed {
        value: value.as_str(),
    }
    .shorten(&label);
    let direct = shorten(
        Borrowed {
            value: value.as_str(),
        },
        &label,
    );
    assert!(std::ptr::eq(method.0, direct.0));
    assert!(std::ptr::eq(method.1, direct.1));
}

#[test]
fn where_lifetime_bounds_keep_owner_and_method_dependencies() {
    let value = String::from("data");
    let label = String::from("short");
    let method = Borrowed {
        value: value.as_str(),
    }
    .where_shorten(&label);
    let direct = where_shorten(
        Borrowed {
            value: value.as_str(),
        },
        &label,
    );
    assert!(std::ptr::eq(method.0, direct.0));
    assert!(std::ptr::eq(method.1, direct.1));
}

#[ergonomics::method]
fn same_lifetime<'data, T: ?Sized>(owner: &'data Borrowed<'data, T>) -> &'data T {
    owner.value
}

#[test]
fn lifetime_used_in_owner_and_receiver_is_one_owner_parameter() {
    let value = String::from("same lifetime");
    let owner = Borrowed {
        value: value.as_str(),
    };
    assert!(std::ptr::eq(owner.same_lifetime(), same_lifetime(&owner)));
}

fn identity(value: &str) -> &str {
    value
}

#[ergonomics::method]
fn projection<'data, T: ?Sized>(_owner: Borrowed<'data, T>) -> fn(&str) -> &str {
    identity
}

#[ergonomics::method]
fn boxed_projection<'data, T: ?Sized>(_owner: Borrowed<'data, T>) -> Box<dyn Fn(&str) -> &str> {
    Box::new(identity)
}

#[test]
fn function_pointer_outputs_keep_their_own_elision_scope() {
    let value = String::from("data");
    let project = Borrowed {
        value: value.as_str(),
    }
    .projection();
    let input = String::from("input");
    assert_eq!(project(&input).as_ptr(), input.as_ptr());
    assert_eq!(
        projection(Borrowed {
            value: value.as_str()
        })(&input),
        "input"
    );
}

#[test]
fn fn_trait_outputs_keep_their_own_elision_scope() {
    let value = String::from("data");
    let project = Borrowed {
        value: value.as_str(),
    }
    .boxed_projection();
    let input = String::from("input");
    assert_eq!(project(&input).as_ptr(), input.as_ptr());
    assert_eq!(
        boxed_projection(Borrowed {
            value: value.as_str()
        })(&input),
        "input"
    );
}
