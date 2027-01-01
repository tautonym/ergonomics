mod nested {
    pub(super) struct Owner {
        r#match: (((u8, u16),),),
    }

    #[ergonomics::forward(fields = r#match.0.0, copy)]
    impl Owner {
        #[forward(field = 1)]
        pub(super) fn revision(&self) -> u16;

        #[forward(field = 0)]
        fn private_kind(&self) -> u8;

        pub(super) fn new() -> Self {
            Self {
                r#match: (((3, 144),),),
            }
        }

        pub(super) fn kind(&self) -> u8 {
            self.private_kind()
        }
    }
}

#[test]
fn nested_tuple_members_and_restricted_visibility_are_preserved() {
    let owner = nested::Owner::new();
    assert_eq!(owner.revision(), 144);
    assert_eq!(owner.kind(), 3);
}

struct RawFields {
    r#type: u8,
}

struct RawOwner {
    r#struct: RawFields,
}

#[ergonomics::forward(fields = r#struct, copy)]
impl RawOwner {
    fn r#type(&self) -> u8;

    #[forward(field = r#type)]
    fn kind(&self) -> u8;
}

#[test]
fn raw_identifiers_work_for_targets_methods_and_aliases() {
    let owner = RawOwner {
        r#struct: RawFields { r#type: 5 },
    };
    assert_eq!(owner.r#type(), 5);
    assert_eq!(owner.kind(), 5);
}

struct ReadCounter<'a> {
    fields: RawFields,
    reads: &'a std::cell::Cell<usize>,
}

impl std::ops::Deref for ReadCounter<'_> {
    type Target = RawFields;

    fn deref(&self) -> &Self::Target {
        self.reads.set(self.reads.get() + 1);
        &self.fields
    }
}

struct CountedOwner<'a> {
    inner: ReadCounter<'a>,
}

#[ergonomics::forward(fields = inner, copy)]
impl CountedOwner<'_> {
    #[forward(field = r#type)]
    fn kind(&self) -> u8;
}

#[ergonomics::forward(fields = inner, borrow)]
impl CountedOwner<'_> {
    #[forward(field = r#type)]
    fn kind_ref(&self) -> &u8;
}

#[test]
fn a_deref_prefix_is_evaluated_once_for_each_field_read() {
    let reads = std::cell::Cell::new(0);
    let owner = CountedOwner {
        inner: ReadCounter {
            fields: RawFields { r#type: 8 },
            reads: &reads,
        },
    };
    assert_eq!(owner.kind(), 8);
    assert_eq!(reads.get(), 1);
    assert_eq!(*owner.kind_ref(), 8);
    assert_eq!(reads.get(), 2);
}
