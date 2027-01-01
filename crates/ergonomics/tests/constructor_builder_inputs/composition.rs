struct Collection<T>(Vec<T>);

#[ergonomics::builder]
impl<T> Collection<T> {
    #[builder]
    fn new(values: impl IntoIterator<Item = T>) -> Self {
        Self(values.into_iter().collect())
    }

    #[builder]
    fn append(&mut self, values: impl IntoIterator<Item = T>) -> usize {
        self.0.extend(values);
        self.0.len()
    }

    #[builder]
    fn len(&self) -> usize {
        self.0.len()
    }
}

#[test]
fn selected_constructor_and_methods_share_their_original_impl() {
    let mut collection = Collection::<u16>::builder().values([1, 2]).build();
    assert_eq!(collection.append_builder().values([3]).call(), 3);
    assert_eq!(collection.len_builder().call(), 3);
    assert_eq!(collection.0, [1, 2, 3]);
    assert_eq!(Collection::new([4]).len(), 1);
}

struct Hygienic<__ErgonomicsInput0>(__ErgonomicsInput0);

#[ergonomics::builder]
impl<__ErgonomicsInput0> Hygienic<__ErgonomicsInput0> {
    #[builder]
    fn r#try(r#type: impl Into<__ErgonomicsInput0>) -> Self {
        Self(r#type.into())
    }
}

#[test]
fn raw_setters_and_authored_generic_names_do_not_collide_with_hidden_inputs() {
    let value = Hygienic::<u16>::builder().r#type(7_u8).build();
    assert_eq!(value.0, 7);
    assert_eq!(Hygienic::<u16>::r#try(8_u8).0, 8);
}
