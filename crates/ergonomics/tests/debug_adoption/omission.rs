use core::fmt;

struct Secret(u8);

#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Client<T> {
    #[debug(show)]
    limit: u8,
    #[debug(omit)]
    observer: T,
}

struct Expected<'a>(&'a Client<Secret>);

impl fmt::Debug for Expected<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Client")
            .field("limit", &self.0.limit)
            .finish()
    }
}

#[test]
fn silent_omission_matches_authored_formatting_without_requiring_debug() {
    let value = Client {
        limit: 31,
        observer: Secret(7),
    };
    let expected = Expected(&value);
    assert_eq!(format!("{value:?}"), "Client { limit: 31 }");
    assert_eq!(format!("{value:?}"), format!("{expected:?}"));
    assert_eq!(format!("{value:#?}"), format!("{expected:#?}"));
    assert_eq!(format!("{value:#x?}"), format!("{expected:#x?}"));
    assert_eq!(value.observer.0, 7);
}

#[derive(ergonomics::Debug)]
struct Silent {
    #[debug(omit)]
    secret: Secret,
}

#[derive(ergonomics::Debug)]
struct Hidden {
    #[debug(omit)]
    secret: Secret,
    #[debug(skip)]
    internal: Secret,
}

#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
struct Incomplete(#[debug(omit)] Secret);

#[derive(ergonomics::Debug)]
struct Tuple(#[debug(omit)] Secret, u8);

#[test]
fn omission_preserves_skip_and_explicit_nonexhaustive_signals() {
    let silent = Silent { secret: Secret(1) };
    let hidden = Hidden {
        secret: Secret(2),
        internal: Secret(3),
    };
    let incomplete = Incomplete(Secret(4));
    let tuple = Tuple(Secret(5), 6);
    assert_eq!(format!("{silent:?}"), "Silent");
    assert_eq!(format!("{hidden:?}"), "Hidden { .. }");
    assert_eq!(format!("{incomplete:?}"), "Incomplete(..)");
    assert_eq!(format!("{tuple:?}"), "Tuple(6)");
    assert_eq!(
        (silent.secret.0, hidden.secret.0, hidden.internal.0),
        (1, 2, 3)
    );
    assert_eq!((incomplete.0 .0, tuple.0 .0, tuple.1), (4, 5, 6));
}

#[derive(ergonomics::Debug)]
enum Event {
    Named {
        #[debug(omit)]
        secret: Secret,
    },
    Tuple(#[debug(omit)] Secret),
    Empty,
}

#[test]
fn all_omitted_variants_keep_their_name_without_a_synthetic_marker() {
    let named = Event::Named { secret: Secret(7) };
    let tuple = Event::Tuple(Secret(8));
    assert_eq!(format!("{named:?}"), "Named");
    assert_eq!(format!("{tuple:?}"), "Tuple");
    assert_eq!(format!("{:?}", Event::Empty), "Empty");
    if let Event::Named { secret } = named {
        assert_eq!(secret.0, 7);
    }
    if let Event::Tuple(secret) = tuple {
        assert_eq!(secret.0, 8);
    }
}
