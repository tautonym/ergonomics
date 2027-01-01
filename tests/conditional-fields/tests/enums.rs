use ergonomics_conditional_fixture::enums::{Event, Mode, Tuple};

#[test]
fn catalogs_are_dense_without_rewriting_authored_discriminants() {
    let expected = [
        ("base", -9),
        #[cfg(feature = "telemetry")]
        ("metrics", 7),
        #[cfg(feature = "compression")]
        ("packed", 42),
    ];
    assert_eq!(Mode::COUNT, expected.len());
    assert_eq!(Mode::CODES.len(), expected.len());
    for (index, (mode, (code, repr))) in Mode::ALL.into_iter().zip(expected).enumerate() {
        assert_eq!(mode.index(), index);
        assert_eq!(mode as i16, repr);
        assert_eq!(mode.as_str(), code);
        assert_eq!(Mode::from_index(index), Some(mode));
        assert_eq!(Mode::parse_code(code), Some(mode));
        assert_eq!(Mode::CODES[index], code);
    }
    assert!(Mode::from_index(Mode::COUNT).is_none());
    assert!(Mode::parse_code("removed").is_none());
}

#[test]
fn selected_defaults_and_standard_adapters_agree() {
    #[cfg(feature = "telemetry")]
    assert_eq!(Mode::default(), Mode::Metrics);
    #[cfg(not(feature = "telemetry"))]
    assert_eq!(Mode::default(), Mode::Base);
    assert_eq!("b".parse::<Mode>().unwrap(), Mode::Base);
    assert_eq!(Mode::Base.to_string(), "base");
    #[cfg(not(feature = "telemetry"))]
    assert!("metrics".parse::<Mode>().is_err());
    #[cfg(not(feature = "compression"))]
    assert!("packed".parse::<Mode>().is_err());
}

#[test]
fn variant_views_and_extraction_follow_selected_payload_arity() {
    let value = Event::Data {
        #[cfg(feature = "telemetry")]
        attempts: 3,
        value: String::from("owned"),
        #[cfg(feature = "compression")]
        encoded: true,
    };
    assert!(value.is_data());
    assert!(!value.is_idle());
    #[cfg(all(feature = "telemetry", feature = "compression"))]
    assert_eq!(
        value.as_data().map(|(a, b, c)| (*a, b.as_str(), *c)),
        Some((3, "owned", true))
    );
    #[cfg(all(feature = "telemetry", not(feature = "compression")))]
    assert_eq!(
        value.as_data().map(|(a, b)| (*a, b.as_str())),
        Some((3, "owned"))
    );
    #[cfg(all(not(feature = "telemetry"), feature = "compression"))]
    assert_eq!(
        value.as_data().map(|(a, b)| (a.as_str(), *b)),
        Some(("owned", true))
    );
    #[cfg(not(any(feature = "telemetry", feature = "compression")))]
    assert_eq!(value.as_data().map(String::as_str), Some("owned"));
    let payload = value.try_into_data().unwrap();
    #[cfg(feature = "telemetry")]
    assert_eq!(payload.1, "owned");
    #[cfg(all(not(feature = "telemetry"), feature = "compression"))]
    assert_eq!(payload.0, "owned");
    #[cfg(not(any(feature = "telemetry", feature = "compression")))]
    assert_eq!(payload, "owned");
    assert!(Event::<String>::Idle.is_idle());
    #[cfg(feature = "telemetry")]
    assert!(Event::<String>::Tick.is_tick());
}

#[test]
fn tuple_access_uses_selected_positions_for_borrows_and_moves() {
    let value = Tuple(
        #[cfg(feature = "telemetry")]
        3,
        String::from("retained"),
        #[cfg(feature = "compression")]
        true,
    );
    assert_eq!(value.value(), "retained");
    assert_eq!(value.into_value(), "retained");
}
