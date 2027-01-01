use ergonomics::Access;

#[test]
fn explicit_names_select_original_positions() {
    #[derive(Access)]
    struct Record(
        u8,
        #[get(name = payload)] String,
        bool,
        #[get(copy, name = count)] usize,
    );

    let record = Record(7, "events".into(), true, 9);
    assert_eq!((record.0, record.2), (7, true));
    assert!(core::ptr::eq(record.payload(), &record.1));
    assert_eq!(record.count(), 9);
}

#[test]
fn double_digit_indexes_do_not_alias_earlier_fields() {
    #[derive(Access)]
    struct Wide(
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        #[get(copy, name = last)] u16,
    );

    let wide = Wide(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 1200);
    let prefix = [
        wide.0, wide.1, wide.2, wide.3, wide.4, wide.5, wide.6, wide.7, wide.8, wide.9, wide.10,
        wide.11,
    ];
    assert_eq!(prefix, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    assert_eq!(wide.last(), 1200);
}

#[test]
fn exact_borrow_needs_no_payload_traits() {
    struct Opaque(u8);
    #[derive(Access)]
    struct Wrapper<T>(#[get(name = inner)] T);

    let wrapper = Wrapper(Opaque(3));
    assert_eq!(wrapper.inner().0, 3);
    assert!(core::ptr::eq(wrapper.inner(), &wrapper.0));
}

#[test]
fn optional_views_borrow_one_level_and_preserve_none() {
    #[derive(Access)]
    struct Optional<T>(
        #[get(option_ref, name = record)] Option<T>,
        #[get(option_deref, name = label)] Option<String>,
        #[get(option_ref, name = nested)] Option<Option<T>>,
    );

    let present = Optional(Some(7), Some("worker".into()), Some(None));
    assert!(core::ptr::eq(
        present.record().unwrap(),
        present.0.as_ref().unwrap()
    ));
    assert_eq!(present.label(), Some("worker"));
    assert_eq!(present.nested(), Some(&None));
    let absent = Optional::<u8>(None, None, None);
    assert_eq!(absent.record(), None);
    assert_eq!(absent.label(), None);
    assert_eq!(absent.nested(), None);
}

#[test]
fn empty_and_unselected_tuple_structs_remain_ordinary_values() {
    #[derive(Access)]
    struct Empty();
    #[derive(Access)]
    struct Unselected(String, u8);

    let Empty() = Empty();
    let Unselected(text, count) = Unselected("plain".into(), 2);
    assert_eq!((text.as_str(), count), ("plain", 2));
}

#[test]
fn raw_method_names_remain_explicit() {
    #[derive(Access)]
    struct Raw(
        #[get(name = r#type)]
        #[into(name = r#match)]
        String,
    );

    let raw = Raw("named".into());
    assert_eq!(raw.r#type(), "named");
    assert_eq!(raw.r#match(), "named");
}

#[test]
fn compiler_filtered_fields_use_the_resulting_tuple_layout() {
    #[derive(Access)]
    struct Filtered(
        #[cfg(any())] NeverDefined,
        #[get(copy, name = selected)] u8,
        #[cfg_attr(all(), cfg(any()))] AlsoNeverDefined,
        u16,
        #[get(name = tail)] String,
    );

    let filtered = Filtered(3, 500, "last".into());
    assert_eq!(filtered.selected(), 3);
    assert_eq!(filtered.1, 500);
    assert!(core::ptr::eq(filtered.tail(), &filtered.2));
}
