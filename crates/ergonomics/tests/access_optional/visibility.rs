mod api {
    #[derive(ergonomics::Access)]
    pub struct Public {
        #[get(option_deref)]
        label: Option<String>,
        #[get(copy, const_fn, vis = pub(crate))]
        retries: u8,
        #[get(option_ref, vis = pub(self))]
        #[into(vis = pub(crate))]
        value: Option<u8>,
    }

    impl Public {
        pub fn new() -> Self {
            Self {
                label: Some(String::from("public")),
                retries: 3,
                value: Some(7),
            }
        }

        pub fn has_value(&self) -> bool {
            self.value().is_some()
        }
    }

    mod child {
        #[derive(ergonomics::Access)]
        pub struct Restricted {
            #[get(option_deref, vis = pub(super))]
            parent: Option<String>,
            #[get(option_ref, vis = pub(in crate::visibility::api))]
            #[into(vis = pub(in crate::visibility::api))]
            ancestor: Option<u8>,
        }

        impl Restricted {
            pub(super) fn new() -> Self {
                Self {
                    parent: Some(String::from("parent")),
                    ancestor: Some(11),
                }
            }
        }
    }

    pub fn restricted_values() -> (String, Option<u8>) {
        let value = child::Restricted::new();
        let parent = value.parent().unwrap().to_owned();
        assert_eq!(value.ancestor(), Some(&11));
        (parent, value.into_ancestor())
    }

    #[derive(ergonomics::Access)]
    pub struct Independent {
        #[get(option_deref, name = display_name, vis = pub)]
        #[into(name = take_label, vis = pub(self))]
        label: Option<String>,
    }

    impl Independent {
        pub fn new() -> Self {
            Self {
                label: Some(String::from("independent")),
            }
        }
    }

    pub fn consume_label(value: Independent) -> Option<String> {
        value.take_label()
    }
}

mod sibling {
    pub fn inspect() -> (Option<String>, u8, bool) {
        let value = super::api::Public::new();
        let label = value.label().map(str::to_owned);
        let retries = value.retries();
        let present = value.has_value();
        assert_eq!(value.into_value(), Some(7));
        (label, retries, present)
    }
}

#[test]
fn omitted_visibility_stays_public_and_crate_visibility_reaches_siblings() {
    assert_eq!(sibling::inspect(), (Some(String::from("public")), 3, true));
}

#[test]
fn parent_and_ancestor_restrictions_use_rust_module_rules() {
    assert_eq!(api::restricted_values(), (String::from("parent"), Some(11)));
}

#[test]
fn getter_and_projection_visibility_are_independent() {
    let value = api::Independent::new();
    let getter: fn(&api::Independent) -> Option<&str> = api::Independent::display_name;
    assert_eq!(getter(&value), Some("independent"));
    assert_eq!(api::consume_label(value).as_deref(), Some("independent"));
}
