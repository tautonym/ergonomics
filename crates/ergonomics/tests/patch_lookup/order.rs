//! Observable source, view, and parser ordering with short-circuit errors.

use std::sync::Mutex;

#[test]
fn lookups_views_and_parsers_follow_declaration_order() {
    static EVENTS: Mutex<Vec<(&str, &str)>> = Mutex::new(Vec::new());

    struct Raw {
        key: &'static str,
    }

    impl AsRef<str> for Raw {
        fn as_ref(&self) -> &str {
            EVENTS.lock().unwrap().push(("view", self.key));
            "7"
        }
    }

    fn parse(key: &'static str, text: &str) -> Result<u8, ()> {
        EVENTS.lock().unwrap().push(("parse", key));
        text.parse().map_err(|_| ())
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ()))]
    struct Values {
        #[patch(key = "z", parse = parse)]
        first: u8,
        #[patch(key = "missing", parse = parse)]
        absent: u8,
        #[patch(key = "a", parse = parse)]
        last: u8,
    }

    let patch = ValuesPatch::try_from_lookup(|key| {
        EVENTS.lock().unwrap().push(("lookup", key));
        Ok((key != "missing").then_some(Raw { key }))
    })
    .unwrap();
    let updated = patch.apply(Values {
        first: 1,
        absent: 2,
        last: 3,
    });
    assert_eq!((updated.first, updated.absent, updated.last), (7, 2, 7));
    assert_eq!(
        *EVENTS.lock().unwrap(),
        [
            ("lookup", "z"),
            ("view", "z"),
            ("parse", "z"),
            ("lookup", "missing"),
            ("lookup", "a"),
            ("view", "a"),
            ("parse", "a"),
        ]
    );
}

#[test]
fn lookup_failure_returns_the_original_error_and_stops_before_later_keys() {
    struct ReadError(Box<u8>);

    fn parse(_: &'static str, text: &str) -> Result<u8, ReadError> {
        text.parse().map_err(|_| ReadError(Box::new(9)))
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ReadError))]
    struct Values {
        #[patch(key = "first", parse = parse)]
        first: u8,
        #[patch(key = "second", parse = parse)]
        second: u8,
        #[patch(key = "last", parse = parse)]
        last: u8,
    }

    let mut supplied = Some(ReadError(Box::new(23)));
    let identity = &*supplied.as_ref().unwrap().0 as *const u8;
    let mut looked_up = Vec::new();
    let rejected = ValuesPatch::try_from_lookup(|key| {
        looked_up.push(key);
        if key == "second" {
            Err(supplied.take().unwrap())
        } else {
            Ok(Some("5"))
        }
    })
    .err()
    .unwrap();
    assert_eq!(&*rejected.0 as *const u8, identity);
    assert_eq!(looked_up, ["first", "second"]);
    let untouched = ValuesPatch::new().apply(Values {
        first: 1,
        second: 2,
        last: 3,
    });
    assert_eq!(
        (untouched.first, untouched.second, untouched.last),
        (1, 2, 3)
    );
}

#[test]
fn parser_failure_stops_before_the_next_source_lookup() {
    static EVENTS: Mutex<Vec<&str>> = Mutex::new(Vec::new());

    fn parse(key: &'static str, _: &str) -> Result<u8, &'static str> {
        EVENTS.lock().unwrap().push(key);
        if key == "bad" {
            Err("first parser failure")
        } else {
            Ok(1)
        }
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = &'static str))]
    struct Values {
        #[patch(key = "good", parse = parse)]
        good: u8,
        #[patch(key = "bad", parse = parse)]
        bad: u8,
        #[patch(key = "later", parse = parse)]
        later: u8,
    }

    let mut looked_up = Vec::new();
    let error = ValuesPatch::try_from_lookup(|key| {
        looked_up.push(key);
        Ok(Some("value"))
    })
    .err()
    .unwrap();
    assert_eq!(error, "first parser failure");
    assert_eq!(looked_up, ["good", "bad"]);
    assert_eq!(*EVENTS.lock().unwrap(), ["good", "bad"]);
    let original = ValuesPatch::new().apply(Values {
        good: 7,
        bad: 8,
        later: 9,
    });
    assert_eq!((original.good, original.bad, original.later), (7, 8, 9));
}
