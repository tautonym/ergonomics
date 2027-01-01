struct Record {
    title: String,
    values: Vec<u8>,
}

#[ergonomics::method]
fn selected<'record>(record: &'record Record, key: &str) -> Option<&'record str> {
    (key == "title").then_some(record.title.as_str())
}

#[ergonomics::method]
fn selected_mut<'record>(record: &'record mut Record, key: &str) -> Option<&'record mut [u8]> {
    (key == "values").then_some(record.values.as_mut_slice())
}

type View<'view> = Option<&'view str>;

#[ergonomics::method]
fn view(record: &Record) -> &str {
    record.title.as_str()
}

#[ergonomics::method]
fn optional_view(record: &Record) -> View<'_> {
    Some(record.title.as_str())
}

#[ergonomics::method]
fn projected(record: &Record, project: impl for<'text> Fn(&'text str) -> &'text str) -> &str {
    project(record.title.as_str())
}

fn first_word(text: &str) -> &str {
    text.split_once(' ').map_or(text, |(first, _)| first)
}

fn record() -> Record {
    Record {
        title: "event stream".into(),
        values: vec![1, 2, 3],
    }
}

#[test]
fn explicit_output_lifetime_is_independent_of_other_input_borrows() {
    let record = record();
    let borrowed = {
        let key = String::from("title");
        record.selected(&key).unwrap()
    };
    let direct = {
        let key = String::from("title");
        selected(&record, &key).unwrap()
    };
    assert!(std::ptr::eq(borrowed, direct));
    assert_eq!(borrowed.as_ptr(), record.title.as_ptr());
    assert_eq!(record.selected("missing"), None);
}

#[test]
fn mutable_output_borrows_the_original_owner_storage() {
    let mut record = record();
    let pointer = record.values.as_ptr();
    let values = {
        let key = String::from("values");
        record.selected_mut(&key).unwrap()
    };
    assert_eq!(values.as_ptr(), pointer);
    values[1] = 8;
    assert_eq!(selected_mut(&mut record, "values").unwrap(), [1, 8, 3]);
}

#[test]
fn elided_and_aliased_views_keep_their_authored_lifetimes() {
    let record = record();
    let exact: fn(&Record) -> &str = Record::view;
    assert!(std::ptr::eq(exact(&record), view(&record)));
    assert_eq!(record.optional_view(), optional_view(&record));
    assert_eq!(record.view(), "event stream");
}

#[test]
fn higher_ranked_callback_lifetimes_remain_local_to_the_callback() {
    let record = record();
    let callback: for<'a> fn(&'a str) -> &'a str = first_word;
    assert_eq!(record.projected(callback), "event");
    assert!(std::ptr::eq(
        record.projected(callback),
        projected(&record, callback)
    ));
    assert_eq!(record.projected(|text| text), "event stream");
}
