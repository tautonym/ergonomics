use ergonomics::Variants;

#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Variants)]
enum Names {
    #[variant(is, as_ref, try_into)]
    HTTPError(u16),
    #[variant(is, as_ref, try_into)]
    HTTP2Frame(u8),
    #[variant(is, as_ref, try_into, name = received)]
    Record(String),
    #[variant(is, as_ref, try_into)]
    r#type(u8),
    #[variant(is, as_ref, try_into)]
    _1,
}

#[test]
fn acronym_raw_underscore_and_explicit_names_produce_usable_methods() {
    let error = Names::HTTPError(503);
    assert!(error.is_http_error());
    assert_eq!(error.as_http_error(), Some(&503));
    assert_eq!(error.try_into_http_error().ok(), Some(503));
    let frame = Names::HTTP2Frame(2);
    assert!(frame.is_http2_frame());
    assert_eq!(frame.as_http2_frame(), Some(&2));
    assert_eq!(frame.try_into_http2_frame().ok(), Some(2));
    let record = Names::Record(String::from("payload"));
    assert!(record.is_received());
    assert_eq!(record.as_received().map(String::as_str), Some("payload"));
    assert_eq!(
        record.try_into_received().ok(),
        Some(String::from("payload"))
    );
    let raw = Names::r#type(4);
    assert!(raw.is_type());
    assert_eq!(raw.as_type(), Some(&4));
    assert_eq!(raw.try_into_type().ok(), Some(4));
    let underscore = Names::_1;
    assert!(underscore.is__1());
    assert_eq!(underscore.as__1(), Some(()));
    assert!(underscore.try_into__1().is_ok());
}

mod constant_names {
    #[allow(non_upper_case_globals)]
    const value: u8 = 99;

    #[allow(non_snake_case)]
    #[derive(ergonomics::Variants)]
    enum Event<const N: usize> {
        #[variant(as_ref, try_into)]
        Data { value: u8, N: usize },
    }

    #[test]
    fn payload_field_names_do_not_capture_constants_or_generic_parameters() {
        let event = Event::<4>::Data { value: 3, N: 4 };
        assert_eq!(value, 99);
        assert_eq!(event.as_data(), Some((&3, &4)));
        assert_eq!(event.try_into_data().ok(), Some((3, 4)));
    }
}

#[derive(Variants)]
enum Selected {
    #[variant(is)]
    Probe(u8),
    #[variant(as_ref)]
    View(String),
    #[variant(try_into)]
    Take(String),
    Hidden(u8),
}

#[test]
fn each_operation_can_be_selected_without_requesting_the_others() {
    let probe = Selected::Probe(1);
    assert!(probe.is_probe());
    let Selected::Probe(value) = probe else {
        panic!("probe");
    };
    assert_eq!(value, 1);
    assert_eq!(
        Selected::View(String::from("view"))
            .as_view()
            .map(String::as_str),
        Some("view")
    );
    assert_eq!(
        Selected::Take(String::from("take")).try_into_take().ok(),
        Some(String::from("take"))
    );
    let Selected::Hidden(value) = Selected::Hidden(7) else {
        panic!("hidden");
    };
    assert_eq!(value, 7);
}

mod public_api {
    #[derive(ergonomics::Variants)]
    pub enum Event {
        #[variant(is, as_ref, try_into)]
        Payload(String),
    }
}

#[test]
fn selected_helpers_on_public_enums_are_public() {
    let event = public_api::Event::Payload(String::from("public"));
    assert!(event.is_payload());
    assert_eq!(event.as_payload().map(String::as_str), Some("public"));
    assert_eq!(event.try_into_payload().ok(), Some(String::from("public")));
}
