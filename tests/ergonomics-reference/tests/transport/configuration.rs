//! Configuration scenarios.

use super::*;

#[test]
fn checked_endpoints_keep_canonical_socket_identity() {
    let ipv4: Endpoint = "127.0.0.1:7000".parse().unwrap();
    let ipv6: Endpoint = "[::1]:7000".parse().unwrap();
    let expanded: Endpoint = "[0:0:0:0:0:0:0:1]:7000".parse().unwrap();

    assert_eq!(ipv4.to_string(), "127.0.0.1:7000");
    assert_eq!(ipv6.to_string(), "[::1]:7000");
    assert_eq!(ipv6, expanded);
    assert_eq!(HashSet::from([ipv4, ipv6, expanded]).len(), 2);
    assert_eq!(Endpoint::try_from(ipv4.into_inner()).unwrap(), ipv4);
}

#[test]
fn malformed_endpoint_preserves_its_parse_error_source() {
    let error = "broker.example:7000".parse::<Endpoint>().unwrap_err();
    assert!(matches!(&error, EndpointError::InvalidAddress(_)));
    assert!(error.source().unwrap().is::<AddrParseError>());
    assert!(error
        .to_string()
        .starts_with("invalid destination address:"));
}

#[test]
fn zero_port_is_rejected_by_both_checked_adapters() {
    assert!(matches!(
        "127.0.0.1:0".parse::<Endpoint>(),
        Err(EndpointError::ZeroPort)
    ));
    let socket: SocketAddr = "[::1]:0".parse().unwrap();
    assert!(matches!(
        Endpoint::try_from(socket),
        Err(EndpointError::ZeroPort)
    ));
}

#[test]
fn omitted_options_use_the_declared_default_policy() {
    let built = ConnectionPlan::builder()
        .endpoint(endpoint())
        .build()
        .unwrap();
    let direct = ConnectionPlan::new(endpoint(), TransportOptions::default()).unwrap();

    assert_eq!(built.endpoint(), direct.endpoint());
    assert_eq!(built.options(), direct.options());
    assert_eq!(built.options().connect_timeout(), Duration::from_secs(5));
    assert_eq!(built.options().max_frame_bytes(), 1_048_576);
    assert_eq!(built.options().max_buffered_bytes(), 8_388_608);
}

#[test]
fn supplied_options_reach_the_same_checked_constructor() {
    let options = TransportOptions::default()
        .with_connect_timeout(Duration::from_millis(250))
        .with_max_frame_bytes(32)
        .with_max_buffered_bytes(64);
    let direct = ConnectionPlan::new(endpoint(), options.clone()).unwrap();
    let built = ConnectionPlan::builder()
        .options(options)
        .endpoint(endpoint())
        .build()
        .unwrap();

    assert_eq!(built.options(), direct.options());
    assert_eq!(
        built.options().connect_timeout(),
        Duration::from_millis(250)
    );
    assert_eq!(built.options().max_frame_bytes(), 32);
    assert_eq!(built.options().max_buffered_bytes(), 64);
}

#[test]
fn edited_options_cannot_bypass_connection_validation() {
    let invalid = [
        (
            TransportOptions::default().with_connect_timeout(Duration::ZERO),
            PlanError::ZeroTimeout,
        ),
        (
            TransportOptions::default().with_max_frame_bytes(0),
            PlanError::FrameTooSmall {
                actual: 0,
                minimum: FRAME_HEADER_BYTES,
            },
        ),
        (
            TransportOptions::default().with_max_frame_bytes(FRAME_HEADER_BYTES - 1),
            PlanError::FrameTooSmall {
                actual: FRAME_HEADER_BYTES - 1,
                minimum: FRAME_HEADER_BYTES,
            },
        ),
        (
            TransportOptions::default()
                .with_max_frame_bytes(64)
                .with_max_buffered_bytes(63),
            PlanError::BufferTooSmall {
                frame: 64,
                buffered: 63,
            },
        ),
    ];
    for (options, expected) in invalid {
        let actual = ConnectionPlan::builder()
            .endpoint(endpoint())
            .options(options)
            .build()
            .unwrap_err();
        assert_eq!(actual, expected);
    }
}
