#[derive(ergonomics::Clone, ergonomics::Debug, ergonomics::Access)]
pub struct Selected<
    #[cfg(test)] 'a,
    #[cfg(any())] 'removed,
    #[cfg(test)] T,
    #[cfg(any())] Removed,
    #[cfg(test)] const N: usize,
    #[cfg(any())] const DROPPED: usize,
> {
    #[cfg(test)]
    #[get(copy)]
    pub label: &'a str,
    #[cfg(test)]
    #[get]
    pub values: [T; N],
    #[cfg(any())]
    pub discarded: (&'removed Removed, [u8; DROPPED]),
}

#[test]
fn selected_lifetime_type_and_const_parameters_keep_their_owner_scope() {
    let label = String::from("borrowed");
    let value = Selected {
        label: &label,
        values: [3_u8, 5],
    };
    let cloned = value.clone();
    assert_eq!(cloned.label(), "borrowed");
    assert_eq!(cloned.values(), &[3, 5]);
    assert_eq!(
        format!("{cloned:?}"),
        "Selected { label: \"borrowed\", values: [3, 5] }"
    );
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Policy {
    #[cfg_attr(all(), cfg_attr(all(), debug(redact)))]
    pub secret: u8,
    #[cfg_attr(any(), debug(redact))]
    #[cfg_attr(all(), debug(show))]
    pub visible: u8,
}

#[test]
fn cfg_attr_selects_helpers_before_the_derive_reads_policies() {
    let value = Policy {
        secret: 11,
        visible: 13,
    };
    assert_eq!(
        format!("{value:?}"),
        "Policy { secret: \"[redacted]\", visible: 13 }"
    );
    assert_eq!((value.secret, value.visible), (11, 13));
}
