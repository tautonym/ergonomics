#[ergonomics::extension(TextExt)]
impl str {
    fn matching<'text>(&'text self, wanted: &str) -> Option<&'text str> {
        (self == wanted).then_some(self)
    }

    fn selected_input<'input>(&self, input: &'input str) -> Option<&'input str> {
        self.starts_with(input).then_some(input)
    }
}

#[test]
fn unsized_text_views_borrow_from_the_authored_input_only() {
    let text = String::from("audit.events");
    let output = {
        let wanted = String::from("audit.events");
        text.as_str().matching(&wanted).unwrap()
    };
    assert!(std::ptr::eq(output, text.as_str()));

    let lookup: for<'a, 'b> fn(&'a str, &'b str) -> Option<&'a str> = TextExt::matching;
    assert_eq!(lookup(&text, "missing"), None);
    let input = String::from("audit");
    let output = {
        let temporary_owner = String::from("audit.events");
        temporary_owner.as_str().selected_input(&input).unwrap()
    };
    assert!(std::ptr::eq(output, input.as_str()));
}

#[ergonomics::extension(SliceExt)]
impl<T> [T] {
    fn adjacent(&self, index: usize) -> Option<(&T, &T)> {
        Some((self.get(index)?, self.get(index.checked_add(1)?)?))
    }

    fn named_mut<'slice>(&'slice mut self, name: &str, index: usize) -> Option<&'slice mut T> {
        (name == "selected").then(|| self.get_mut(index)).flatten()
    }
}

#[test]
fn generic_unsized_slices_preserve_shared_and_mutable_storage_identity() {
    let mut values = [String::from("first"), String::from("second")];
    let (first, second) = values.as_slice().adjacent(0).unwrap();
    assert!(std::ptr::eq(first, &values[0]));
    assert!(std::ptr::eq(second, &values[1]));
    assert!(values.as_slice().adjacent(usize::MAX).is_none());
    let selected = {
        let key = String::from("selected");
        values.as_mut_slice().named_mut(&key, 1).unwrap()
    };
    selected.push_str(" changed");
    assert_eq!(values[1], "second changed");
    let exact: for<'a, 'b> fn(&'a mut [String], &'b str, usize) -> Option<&'a mut String> =
        SliceExt::<String>::named_mut;
    assert!(exact(&mut values, "missing", 0).is_none());
}

#[ergonomics::extension(StoredExt)]
impl<'stored, T: ?Sized> &'stored T {
    fn referent(&self) -> &'stored T {
        self
    }

    fn into_referent(self) -> &'stored T {
        self
    }
}

fn read_stored<'stored>(value: &'stored str) -> &'stored str {
    let exact: for<'call> fn(&'call &'stored str) -> &'stored str =
        StoredExt::<'stored, str>::referent;
    exact(&value)
}

#[test]
fn stored_lifetimes_outlive_the_temporary_reference_holder() {
    let text = String::from("stored");
    let view = {
        let holder = text.as_str();
        let view = holder.referent();
        assert!(std::ptr::eq(holder.into_referent(), view));
        view
    };
    assert!(std::ptr::eq(read_stored(&text), view));
}

#[ergonomics::extension(BorrowedRecordsExt)]
impl<'item> [&'item str] {
    fn first_matching(&self, wanted: &str) -> Option<&'item str> {
        self.iter().copied().find(|value| *value == wanted)
    }

    fn visit<'records, H>(&'records self, mut handler: H) -> usize
    where
        'item: 'records,
        H: FnMut(&'records &'item str),
    {
        let mut visited = 0;
        for record in self {
            handler(record);
            visited += 1;
        }
        visited
    }
}

#[test]
fn borrowed_record_groups_preserve_item_and_handler_borrow_lifetimes() {
    let source = String::from("audit");
    let retained = {
        let records = [source.as_str(), "other"];
        records.as_slice().first_matching("audit").unwrap()
    };
    assert!(std::ptr::eq(retained, source.as_str()));

    let records = [source.as_str(), "other"];
    let mut seen = Vec::new();
    let visited = records.as_slice().visit(|record| seen.push(*record));
    assert_eq!(visited, 2);
    assert_eq!(seen, ["audit", "other"]);
}
