use ergonomics_reference::parsed_batch::ParsedBatch;
use std::cell::Cell;
use std::num::ParseIntError;
use std::rc::Rc;

#[test]
fn inferred_builder_matches_the_direct_constructor() {
    let records = ["7", "11", "13"];
    let direct = ParsedBatch::parse(records, str::parse::<u32>, records.len()).unwrap();
    let named = ParsedBatch::builder()
        .records(records)
        .parser(str::parse::<u32>)
        .build()
        .unwrap();
    assert_eq!(direct.values(), named.values());
    assert_eq!(named.values(), [7, 11, 13]);
}

#[test]
fn owner_and_constructor_arguments_can_be_written_separately() {
    let batch = ParsedBatch::<u16>::builder::<_, ParseIntError, 3>()
        .records(["2", "3", "not selected"])
        .parser(str::parse::<u16>)
        .take(2)
        .build()
        .unwrap();
    assert_eq!(batch.values(), [2, 3]);
}

#[test]
fn parsing_waits_for_build_and_respects_the_limit() {
    let calls = Cell::new(0);
    let builder = ParsedBatch::builder()
        .records(["4", "5", "6"])
        .parser(|record: &str| {
            calls.set(calls.get() + 1);
            record.parse::<u32>()
        })
        .take(1);
    assert_eq!(calls.get(), 0);
    assert_eq!(builder.build().unwrap().values(), [4]);
    assert_eq!(calls.get(), 1);

    let empty = ParsedBatch::builder()
        .records(["not parsed"])
        .parser(|record: &str| {
            calls.set(calls.get() + 1);
            record.parse::<u32>()
        })
        .take(0)
        .build()
        .unwrap();
    assert!(empty.values().is_empty());
    assert_eq!(calls.get(), 1);
}

#[test]
fn first_error_moves_out_intact_and_stops_the_parser() {
    struct ParseError(Box<u8>);
    let mut error = Some(ParseError(Box::new(42)));
    let original = error.as_ref().unwrap().0.as_ref() as *const u8;
    let mut visited = Vec::new();
    let result = ParsedBatch::builder()
        .records(["ok", "bad", "later"])
        .parser(|record: &str| {
            visited.push(record.to_owned());
            if record == "bad" {
                Err(error.take().unwrap())
            } else {
                Ok(record.len())
            }
        })
        .build();
    let returned = result.err().unwrap();
    assert_eq!(returned.0.as_ref() as *const u8, original);
    assert_eq!(*returned.0, 42);
    assert_eq!(visited, ["ok", "bad"]);
    assert!(error.is_none());
}

#[test]
fn results_follow_the_parsers_lifetime_contract() {
    let owned = {
        let record = String::from("owned");
        ParsedBatch::builder()
            .records([record.as_str()])
            .parser(|value: &str| Ok::<_, ()>(value.to_owned()))
            .build()
            .unwrap()
    };
    assert_eq!(owned.values(), ["owned"]);

    fn borrow(value: &str) -> Result<&str, std::convert::Infallible> {
        Ok(value)
    }
    let record = String::from("borrowed");
    let borrowed = ParsedBatch::builder()
        .records([record.as_str()])
        .parser(borrow)
        .build()
        .unwrap();
    assert_eq!(borrowed.values(), ["borrowed"]);
    assert_eq!(borrowed.values()[0].as_ptr(), record.as_ptr());
}

#[test]
fn abandoned_builder_drops_its_parser_without_running_it() {
    struct Capture(Rc<Cell<usize>>);
    impl Drop for Capture {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    let drops = Rc::new(Cell::new(0));
    let calls = Rc::new(Cell::new(0));
    let capture = Capture(Rc::clone(&drops));
    let called = Rc::clone(&calls);
    let builder = ParsedBatch::builder()
        .records(["unused"])
        .parser(move |value: &str| {
            called.set(called.get() + 1);
            let _keep_capture = &capture;
            Ok::<_, ()>(value.len())
        });
    drop(builder);
    assert_eq!(calls.get(), 0);
    assert_eq!(drops.get(), 1);
}
