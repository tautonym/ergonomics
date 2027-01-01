struct Failure {
    old: u16,
    proposed: u16,
}

#[derive(ergonomics::With)]
struct Config {
    #[with(validate_with_owner = Self::ascending, error = Failure)]
    current: u16,
    #[with(validate = positive, error = &'static str)]
    retries: u8,
    #[with]
    enabled: bool,
    maximum: u16,
}

impl Config {
    fn ascending(&self, proposed: &u16) -> Result<(), Failure> {
        if *proposed > self.current && *proposed <= self.maximum {
            Ok(())
        } else {
            Err(Failure {
                old: self.current,
                proposed: *proposed,
            })
        }
    }
}

fn positive(value: &u8) -> Result<(), &'static str> {
    if *value == 0 {
        Err("zero")
    } else {
        Ok(())
    }
}

fn config() -> Config {
    Config {
        current: 2,
        retries: 1,
        enabled: false,
        maximum: 10,
    }
}

#[test]
fn the_callback_sees_the_original_owner_and_the_proposed_value() {
    let update: fn(Config, u16) -> Result<Config, Failure> = Config::with_current;
    let Ok(updated) = update(config(), 7) else {
        panic!("valid increase")
    };
    assert_eq!(updated.current, 7);
    assert_eq!(updated.maximum, 10);
    assert_eq!(updated.retries, 1);
}

#[test]
fn rejection_returns_the_authored_error_without_extra_error_traits() {
    let Err(error) = config().with_current(12) else {
        panic!("must respect the existing maximum")
    };
    assert_eq!((error.old, error.proposed), (2, 12));
}

#[test]
fn owner_value_only_and_unchecked_setters_coexist() {
    let Ok(value) = config().with_current(4) else {
        panic!("valid increase")
    };
    let value = value.with_retries(3).unwrap().with_enabled(true);
    assert_eq!((value.current, value.retries, value.enabled), (4, 3, true));
    assert!(matches!(value.with_retries(0), Err("zero")));
}

#[test]
fn each_link_in_a_chain_checks_the_current_returned_owner() {
    fn advance(value: Config) -> Result<Config, Failure> {
        value.with_current(5)?.with_current(8)?.with_current(6)
    }
    let Err(error) = advance(config()) else {
        panic!("the final replacement must not move backward")
    };
    assert_eq!((error.old, error.proposed), (8, 6));
}
