struct Record {
    text: String,
    number: u8,
}

#[ergonomics::builder]
impl Record {
    #[builder]
    fn text(&self, #[builder(default = 0)] start: usize) -> &str {
        &self.text[start..]
    }

    #[builder]
    fn number(&mut self) -> &mut u8 {
        &mut self.number
    }

    #[builder]
    fn select<'input>(&self, input: &'input str) -> &'input str {
        input
    }

    #[builder]
    fn apply<'input>(&self, input: &'input str, callback: fn(&str) -> &str) -> &'input str {
        callback(input)
    }

    #[builder]
    fn as_self(&self) -> &Self {
        self
    }

    #[builder]
    fn replace(&mut self, other: Self) -> Self {
        std::mem::replace(self, other)
    }

    #[builder]
    fn bytes<'a>(
        &'a self,
        #[builder(default = 2)] limit: usize,
    ) -> impl Iterator<Item = &'a u8> + 'a {
        self.text.as_bytes().iter().take(limit)
    }

    #[builder]
    fn range(&self, #[builder(default = 3)] end: u8) -> Option<impl Iterator<Item = u8>> {
        Some(0..end)
    }
}

fn record() -> Record {
    Record {
        text: String::from("words"),
        number: 3,
    }
}

#[test]
fn elided_borrowed_outputs_refer_to_the_original_receiver() {
    let record = record();
    let output = record.text_builder().start(1).call();
    assert_eq!(output, "ords");
    assert!(std::ptr::eq(
        output.as_ptr(),
        record.text.as_bytes()[1..].as_ptr()
    ));
    assert!(std::ptr::eq(record.as_self_builder().call(), &record));
}

#[test]
fn mutable_output_keeps_the_receiver_borrow() {
    let mut record = record();
    let pointer = &raw const record.number;
    let number = record.number_builder().call();
    assert_eq!(number as *const u8, pointer);
    *number = 9;
    assert_eq!(record.number, 9);
}

#[test]
fn explicit_output_lifetime_can_outlive_the_receiver() {
    let input = String::from("retained");
    let selected = {
        let record = record();
        record.select_builder().input(input.as_str()).call()
    };
    assert!(std::ptr::eq(selected, input.as_str()));
}

#[test]
fn callback_lifetime_elision_keeps_its_local_scope() {
    let input = String::from("  callback  ");
    let record = record();
    assert_eq!(
        record
            .apply_builder()
            .callback(str::trim)
            .input(&input)
            .call(),
        "callback"
    );
}

#[test]
fn self_inputs_and_outputs_are_owner_types() {
    let mut first = record();
    let old = first
        .replace_builder()
        .other(Record {
            text: String::from("next"),
            number: 7,
        })
        .call();
    assert_eq!(old.text, "words");
    assert_eq!(first.text, "next");
}

#[test]
fn ordinary_and_nested_opaque_outputs_keep_authored_capabilities() {
    let record = record();
    assert_eq!(
        record.bytes_builder().call().copied().collect::<Vec<_>>(),
        b"wo"
    );
    assert_eq!(
        record
            .bytes_builder()
            .limit(3)
            .call()
            .copied()
            .collect::<Vec<_>>(),
        b"wor"
    );
    assert_eq!(
        record.range_builder().call().unwrap().collect::<Vec<_>>(),
        [0, 1, 2]
    );
}

struct Bytes<T: ?Sized>(T);
#[ergonomics::builder]
impl<T: AsRef<[u8]> + ?Sized> Bytes<T> {
    #[builder]
    fn read(&self) -> &[u8] {
        self.0.as_ref()
    }
}

#[test]
fn shared_receiver_can_borrow_an_unsized_owner() {
    let owned = Bytes([1_u8, 2, 3]);
    let borrowed: &Bytes<[u8]> = &owned;
    assert!(std::ptr::eq(borrowed.read_builder().call(), &owned.0[..]));
}
