use std::fmt::Display;

struct Catalog {
    name: String,
}

#[ergonomics::builder]
impl Catalog {
    #[builder]
    fn lookup(&self, name: impl AsRef<str>) -> Option<&str> {
        (name.as_ref() == self.name).then_some(self.name.as_str())
    }

    #[builder]
    fn gather<'text>(&self, values: impl Iterator<Item = &'text str> + 'text) -> Vec<&'text str> {
        values.collect()
    }

    #[builder]
    fn display(&self, value: impl Display) -> String {
        value.to_string()
    }

    #[builder]
    fn mutate(&self, change: impl FnOnce()) {
        change();
    }

    #[builder]
    fn size<'value>(&self, value: impl AsRef<str> + Send + 'value) -> usize {
        value.as_ref().len()
    }
}

#[test]
fn borrowed_output_does_not_retain_the_search_input() {
    let catalog = Catalog {
        name: "events".into(),
    };
    let name = String::from("events");
    let result = catalog.lookup_builder().name(&name).call().unwrap();
    drop(name);
    assert!(std::ptr::eq(result, catalog.name.as_str()));
}

#[test]
fn input_data_can_outlive_the_receiver() {
    let values = [String::from("one"), String::from("two")];
    let output = {
        let catalog = Catalog {
            name: "local".into(),
        };
        catalog
            .gather_builder()
            .values(values.iter().map(String::as_str))
            .call()
    };
    assert!(std::ptr::eq(output[0], values[0].as_str()));
    assert!(std::ptr::eq(output[1], values[1].as_str()));
}

#[test]
fn borrowed_trait_objects_are_sized_stored_inputs() {
    let catalog = Catalog {
        name: "local".into(),
    };
    let value = 17_u8;
    let display: &dyn Display = &value;
    assert_eq!(catalog.display_builder().value(display).call(), "17");
}

#[test]
fn mutable_captures_are_released_after_completion() {
    let catalog = Catalog {
        name: "local".into(),
    };
    let mut text = String::from("event");
    catalog.mutate_builder().change(|| text.push('s')).call();
    assert_eq!(text, "events");
}

#[test]
fn named_lifetime_and_send_bounds_accept_borrowed_values() {
    let catalog = Catalog {
        name: "local".into(),
    };
    let text = String::from("events");
    let builder = catalog.size_builder().value(text.as_str());
    fn require_send<T: Send>(_: &T) {}
    require_send(&builder);
    assert_eq!(builder.call(), 6);
}
