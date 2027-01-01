use super::support::{finish, SuspendOnce};

struct Record {
    title: String,
    values: Vec<u8>,
}

fn record() -> Record {
    Record {
        title: String::from("event stream"),
        values: vec![1, 2, 3],
    }
}

#[ergonomics::method]
async fn selected<'record>(record: &'record Record, key: &str) -> Option<&'record str> {
    SuspendOnce::new().await;
    (key == "title").then_some(record.title.as_str())
}

#[ergonomics::method]
async fn selected_mut<'record>(
    record: &'record mut Record,
    key: &str,
) -> Option<&'record mut [u8]> {
    SuspendOnce::new().await;
    (key == "values").then_some(record.values.as_mut_slice())
}

type View<'a> = Option<&'a str>;

#[ergonomics::method]
async fn view(record: &Record) -> &str {
    SuspendOnce::new().await;
    &record.title
}

#[ergonomics::method]
async fn optional_view(record: &Record) -> View<'_> {
    SuspendOnce::new().await;
    Some(&record.title)
}

#[ergonomics::method]
async fn choose<'value>(_record: &Record, value: &'value str) -> &'value str {
    SuspendOnce::new().await;
    value
}

#[test]
fn shared_output_outlives_unrelated_key_after_future_completes() {
    let record = record();
    let method = {
        let key = String::from("title");
        finish(record.selected(&key)).unwrap()
    };
    let direct = {
        let key = String::from("title");
        finish(selected(&record, &key)).unwrap()
    };
    assert!(std::ptr::eq(method, direct));
    assert_eq!(method.as_ptr(), record.title.as_ptr());
    assert_eq!(finish(record.selected("missing")), None);
}

#[test]
fn mutable_output_borrows_original_storage_after_pending_await() {
    let mut record = record();
    let pointer = record.values.as_ptr();
    let values = {
        let key = String::from("values");
        finish(record.selected_mut(&key)).unwrap()
    };
    assert_eq!(values.as_ptr(), pointer);
    values[1] = 9;
    let direct = finish(selected_mut(&mut record, "values")).unwrap();
    assert_eq!(direct.as_ptr(), pointer);
    assert_eq!(direct, [1, 9, 3]);
}

#[test]
fn elided_and_aliased_output_lifetimes_retain_owner_identity() {
    let record = record();
    assert!(std::ptr::eq(finish(record.view()), finish(view(&record))));
    assert!(std::ptr::eq(
        finish(record.optional_view()).unwrap(),
        finish(optional_view(&record)).unwrap()
    ));
}

#[test]
fn explicit_argument_output_is_independent_of_receiver_lifetime() {
    let value = String::from("selected value");
    let method = {
        let record = record();
        finish(record.choose(&value))
    };
    let direct = {
        let record = record();
        finish(choose(&record, &value))
    };
    assert!(std::ptr::eq(method, direct));
    assert_eq!(method.as_ptr(), value.as_ptr());
}
