use ergonomics::{Access, Builder, With};

struct Failure(u8);

fn nonzero(value: &u8) -> Result<(), Failure> {
    if *value == 0 {
        Err(Failure(7))
    } else {
        Ok(())
    }
}

#[derive(With)]
struct Options {
    #[with(validate = nonzero, error = Failure)]
    retries: u8,
    #[with]
    enabled: bool,
    retained: String,
}

#[test]
fn checked_and_direct_replacements_coexist_without_added_traits() {
    let update: fn(Options, u8) -> Result<Options, Failure> = Options::with_retries;
    let options = Options {
        retries: 1,
        enabled: false,
        retained: String::from("retained"),
    };
    let Ok(options) = update(options, 4) else {
        panic!("valid retry count")
    };
    let options = options.with_enabled(true);
    assert_eq!(options.retries, 4);
    assert!(options.enabled);
    assert_eq!(options.retained, "retained");
}

#[test]
fn rejection_returns_the_exact_error_without_debug_or_error_bounds() {
    let options = Options {
        retries: 1,
        enabled: false,
        retained: String::new(),
    };
    let Err(Failure(code)) = options.with_retries(0) else {
        panic!("must reject zero")
    };
    assert_eq!(code, 7);
}

#[derive(Builder, Access, With)]
struct Composed {
    #[get(copy)]
    #[builder(default = 1)]
    #[with(validate = nonzero, error = Failure)]
    retries: u8,
    #[get(deref)]
    #[builder(into)]
    label: String,
}

#[test]
fn builder_access_and_checked_with_keep_their_selected_contracts() {
    let original = Composed::builder().label("worker").build();
    let Ok(updated) = original.with_retries(3) else {
        panic!("valid retry count")
    };
    assert_eq!(updated.retries(), 3);
    assert_eq!(updated.label(), "worker");
    let unchecked = Composed::builder().label("input").retries(0).build();
    assert_eq!(unchecked.retries(), 0);
}

#[test]
fn checked_methods_can_be_chained_and_repeated_with_question_mark() {
    fn configure(options: Options) -> Result<Options, Failure> {
        Ok(options.with_retries(2)?.with_retries(5)?.with_enabled(true))
    }
    let Ok(value) = configure(Options {
        retries: 1,
        enabled: false,
        retained: String::new(),
    }) else {
        panic!("valid chain")
    };
    assert_eq!(value.retries, 5);
    assert!(value.enabled);
}
