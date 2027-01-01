mod domain {
    #[derive(ergonomics::Validate)]
    #[validate(error = &'static str, check(Self::check))]
    pub struct Public(pub u8);

    impl Public {
        fn check(&self) -> Result<(), &'static str> {
            if self.0 == 1 {
                Ok(())
            } else {
                Err("value")
            }
        }
    }

    #[derive(ergonomics::Validate)]
    #[validate(error = (), name = r#type, vis = pub(crate), check(check))]
    pub struct Renamed;

    fn check(_: &Renamed) -> Result<(), ()> {
        Ok(())
    }

    #[derive(ergonomics::Validate)]
    #[validate(error = (), vis = pub(in crate::visibility), check(restricted))]
    pub struct Restricted;

    fn restricted(_: &Restricted) -> Result<(), ()> {
        Ok(())
    }

    #[derive(ergonomics::Validate)]
    #[validate(error = (), vis = pub(self), check(private))]
    pub struct Private;

    fn private(_: &Private) -> Result<(), ()> {
        Ok(())
    }

    pub fn check_private() -> Result<(), ()> {
        Private.validate()
    }
}

#[test]
fn method_visibility_defaults_to_the_owner_visibility() {
    let check: fn(&domain::Public) -> Result<(), &'static str> = domain::Public::validate;
    assert_eq!(check(&domain::Public(1)), Ok(()));
}

#[test]
fn native_names_and_visibility_overrides_are_preserved() {
    let renamed: fn(&domain::Renamed) -> Result<(), ()> = domain::Renamed::r#type;
    assert_eq!(renamed(&domain::Renamed), Ok(()));
    assert_eq!(domain::Restricted.validate(), Ok(()));
    assert_eq!(domain::check_private(), Ok(()));
}
