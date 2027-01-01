use super::*;

#[test]
fn defaults_agree_through_each_group_and_aggregate_entry() {
    assert_eq!(
        original_io(original::TransportIoTimeouts::default()),
        DEFAULT_VALUES
    );
    assert_eq!(
        adapted_io(adapted::TransportIoTimeouts::default()),
        DEFAULT_VALUES
    );
    assert_eq!(
        original_runtime(original::TransportRuntimeTimeouts::default()),
        DEFAULT_VALUES
    );
    assert_eq!(
        adapted_runtime(adapted::TransportRuntimeTimeouts::default()),
        DEFAULT_VALUES
    );
    assert_eq!(
        original_values(original::TransportTimeouts::default()),
        DEFAULT_VALUES
    );
    assert_eq!(
        adapted_values(adapted::TransportTimeouts::default()),
        DEFAULT_VALUES
    );
    assert_eq!(
        adapted_values(adapted::TransportTimeouts::builder().build()),
        DEFAULT_VALUES
    );
}

#[test]
fn aggregate_overrides_whole_groups_using_the_upstream_runtime_configuration() {
    // Exact values from rafter-transport-tls/tests/support/runtime.rs at
    // f9fb9e68c42c373b806edb24a6f86345a8a28002.
    let original_io = original::TransportIoTimeouts::new(
        Duration::from_millis(100),
        Duration::from_secs(2),
        Duration::from_secs(2),
        Duration::from_secs(2),
    )
    .unwrap();
    let adapted_io = adapted::TransportIoTimeouts::builder()
        .write(Duration::from_secs(2))
        .read(Duration::from_secs(2))
        .handshake(Duration::from_secs(2))
        .connect(Duration::from_millis(100))
        .build()
        .unwrap();
    let original_runtime = original::TransportRuntimeTimeouts::new(
        Duration::from_millis(20),
        Duration::from_millis(5),
        Duration::from_millis(250),
    )
    .unwrap();
    let adapted_runtime = adapted::TransportRuntimeTimeouts::builder()
        .shutdown_grace(Duration::from_millis(250))
        .poll(Duration::from_millis(5))
        .redial(Duration::from_millis(20))
        .build()
        .unwrap();

    assert_eq!(
        adapted_values(adapted::TransportTimeouts::builder().io(adapted_io).build()),
        original_values(original::TransportTimeouts::new(
            original_io,
            Default::default()
        ))
    );
    assert_eq!(
        adapted_values(
            adapted::TransportTimeouts::builder()
                .runtime(adapted_runtime)
                .build()
        ),
        original_values(original::TransportTimeouts::new(
            Default::default(),
            original_runtime
        ))
    );

    let expected = original_values(original::TransportTimeouts::new(
        original_io,
        original_runtime,
    ));
    let forward = adapted::TransportTimeouts::builder()
        .io(adapted_io)
        .runtime(adapted_runtime)
        .build();
    let reverse = adapted::TransportTimeouts::builder()
        .runtime(adapted_runtime)
        .io(adapted_io)
        .build();
    assert_eq!(adapted_values(forward), expected);
    assert_eq!(adapted_values(reverse), expected);
    assert_eq!(
        forward,
        adapted::TransportTimeouts::new(adapted_io, adapted_runtime)
    );
}
