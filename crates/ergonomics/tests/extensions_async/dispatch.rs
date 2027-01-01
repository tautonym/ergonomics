use super::support::{finish, SuspendOnce};

mod helpers {
    use super::SuspendOnce;

    fn double(value: u16) -> u16 {
        value * 2
    }

    #[ergonomics::extension(pub NumberExt)]
    impl u16 {
        fn current(&self) -> u16 {
            *self
        }

        async fn doubled(&self) -> u16
        where
            Self: Sized,
        {
            SuspendOnce::new().await;
            double(*self)
        }

        async fn r#match(&self, r#type: u16) -> bool
        where
            Self: Sized,
        {
            SuspendOnce::new().await;
            *self == r#type
        }
    }
}

#[test]
fn ordinary_trait_import_enables_async_methods_and_retains_module_scope() {
    use helpers::NumberExt;

    assert_eq!(finish(7_u16.doubled()), 14);
    assert!(finish(7_u16.r#match(7)));
    assert_eq!(7_u16.current(), 7);
}

struct External(u16);

impl helpers::NumberExt for External {
    fn current(&self) -> u16 {
        self.0
    }

    async fn doubled(&self) -> u16 {
        SuspendOnce::new().await;
        self.0 * 2
    }

    async fn r#match(&self, r#type: u16) -> bool {
        SuspendOnce::new().await;
        self.0 == r#type
    }
}

#[test]
fn generated_trait_accepts_an_ordinary_native_async_implementation() {
    use helpers::NumberExt;

    let external = External(11);
    assert_eq!(finish(external.doubled()), 22);
    assert!(finish(external.r#match(11)));
    assert_eq!(external.current(), 11);
}

#[test]
fn authored_sized_bounds_leave_sync_members_usable_through_dyn_dispatch() {
    let number = 17_u16;
    let object: &dyn helpers::NumberExt = &number;
    assert_eq!(object.current(), 17);
    let external = External(21);
    let object: &dyn helpers::NumberExt = &external;
    assert_eq!(object.current(), 21);
    assert_eq!(finish(helpers::NumberExt::doubled(&number)), 34);
}

#[test]
fn async_group_can_be_declared_in_an_ordinary_block_scope() {
    #[ergonomics::extension(LocalExt)]
    impl u8 {
        async fn incremented(&self) -> u8 {
            SuspendOnce::new().await;
            self + 1
        }
    }

    assert_eq!(finish(7_u8.incremented()), 8);
    assert_eq!(finish(LocalExt::incremented(&9_u8)), 10);
}
