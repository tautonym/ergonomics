struct View<'data, T: ?Sized>(&'data T);

#[ergonomics::builder]
impl<'data, T: ?Sized> View<'data, T> {
    #[builder]
    fn tied(&'data self) -> &'data T {
        self.0
    }
}

#[ergonomics::builder]
impl<T: ?Sized + 'static> View<'static, T> {
    #[builder]
    fn permanent(&'static self) -> &'static T {
        self.0
    }
}

fn tied<'a, T: ?Sized>(view: &'a View<'a, T>) -> &'a T {
    view.tied_builder().call()
}

#[test]
fn receiver_can_reuse_an_existing_impl_lifetime() {
    let value = String::from("borrowed");
    let view = View(value.as_str());
    assert!(std::ptr::eq(tied(&view), value.as_str()));
}

static PERMANENT: View<'static, str> = View("permanent");

#[test]
fn static_receiver_keeps_a_static_borrowed_result() {
    let result: &'static str = PERMANENT.permanent_builder().call();
    assert!(std::ptr::eq(result, PERMANENT.0));
}
