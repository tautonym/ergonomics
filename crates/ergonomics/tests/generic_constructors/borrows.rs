struct Record<'owner, T, const N: usize> {
    label: &'owner str,
    value: T,
    measured: usize,
}

#[ergonomics::builder]
impl<'owner, T: Default, const N: usize> Record<'owner, T, N> {
    #[builder]
    fn new<'input, U, const M: usize>(
        label: &'owner str,
        values: [U; M],
        inspected: &'input str,
    ) -> Self
    where
        U: Into<T>,
    {
        Self {
            label,
            value: values
                .into_iter()
                .next()
                .map(Into::into)
                .unwrap_or_default(),
            measured: inspected.len() + N + M,
        }
    }
}

#[test]
fn all_owner_and_method_generic_kinds_coexist_and_input_borrow_can_end() {
    let label = String::from("batch");
    let record: Record<'_, u64, 3> = {
        let input = String::from("short");
        Record::builder()
            .inspected(&input)
            .values([7_u16, 9])
            .label(&label)
            .build()
    };
    assert_eq!(record.label, "batch");
    assert_eq!(record.value, 7);
    assert_eq!(record.measured, 10);
}

#[test]
fn owner_and_method_turbofish_keep_each_const_in_its_own_position() {
    let record = Record::<u32, 8>::builder::<u8, 1>()
        .label("explicit")
        .values([6])
        .inspected("x")
        .build();
    assert_eq!((record.value, record.measured), (6, 10));
}

struct Length(usize);

#[ergonomics::builder]
impl Length {
    #[builder]
    fn new<'input, U: AsRef<str> + ?Sized>(input: &'input U) -> Self {
        Self(input.as_ref().len())
    }
}

#[test]
fn method_borrows_support_unsized_inputs_and_late_bound_lifetimes() {
    let built = {
        let input = String::from("owned result");
        Length::builder::<str>().input(input.as_str()).build()
    };
    assert_eq!(built.0, 12);
    assert_eq!(Length::new::<str>("direct").0, 6);
}

struct Denied<'input>(&'input str);
struct Audit;

#[ergonomics::builder]
impl Audit {
    #[builder]
    fn new<'input, U: AsRef<str> + ?Sized>(
        input: &'input U,
        accepted: bool,
    ) -> Result<Self, Denied<'input>> {
        if accepted {
            Ok(Self)
        } else {
            Err(Denied(input.as_ref()))
        }
    }
}

#[test]
fn errors_preserve_the_method_input_lifetime() {
    let input = String::from("rejected");
    let Err(error) = Audit::builder().input(&input).accepted(false).build() else {
        panic!("expected the authored rejection");
    };
    assert!(std::ptr::eq(error.0, input.as_str()));
}

struct Digest(usize);

#[ergonomics::builder]
impl Digest {
    #[builder]
    fn new<F>(select: F) -> Self
    where
        F: for<'text> Fn(&'text str) -> &'text str,
    {
        let owned = String::from("measured");
        Self(select(&owned).len())
    }
}

#[test]
fn higher_ranked_callback_bounds_remain_local_to_the_callback() {
    fn identity(text: &str) -> &str {
        text
    }
    assert_eq!(Digest::builder().select(identity).build().0, 8);
}

struct RawBorrow(usize);

#[ergonomics::builder]
impl RawBorrow {
    #[builder]
    fn new<'r#gen>(text: &'r#gen str) -> Self {
        Self(text.len())
    }
}

#[test]
fn raw_method_lifetime_names_are_preserved() {
    assert_eq!(RawBorrow::builder().text("raw").build().0, 3);
}
