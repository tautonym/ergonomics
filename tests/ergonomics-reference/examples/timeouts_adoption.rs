//! Named inputs for the timeout values used by Rafter's real transport fixture.

#![deny(warnings)]
#![forbid(unsafe_code)]

use std::{error::Error, time::Duration};

use ergonomics_reference::adoption::timeouts::{adapted, original};

fn main() -> Result<(), Box<dyn Error>> {
    // The values come from the pinned upstream tests/support/runtime.rs.
    let before = original::TransportTimeouts::new(
        original::TransportIoTimeouts::new(
            Duration::from_millis(100),
            Duration::from_secs(2),
            Duration::from_secs(2),
            Duration::from_secs(2),
        )?,
        original::TransportRuntimeTimeouts::new(
            Duration::from_millis(20),
            Duration::from_millis(5),
            Duration::from_millis(250),
        )?,
    );

    let io = adapted::TransportIoTimeouts::builder()
        .connect(Duration::from_millis(100))
        .handshake(Duration::from_secs(2))
        .read(Duration::from_secs(2))
        .write(Duration::from_secs(2))
        .build()?;
    let runtime = adapted::TransportRuntimeTimeouts::builder()
        .redial(Duration::from_millis(20))
        .poll(Duration::from_millis(5))
        .shutdown_grace(Duration::from_millis(250))
        .build()?;
    let after = adapted::TransportTimeouts::builder()
        .io(io)
        .runtime(runtime)
        .build();

    assert_eq!(before.connect(), after.connect());
    assert_eq!(before.handshake(), after.handshake());
    assert_eq!(before.read(), after.read());
    assert_eq!(before.write(), after.write());
    assert_eq!(before.redial(), after.redial());
    assert_eq!(
        before.configuration_reprobe(),
        after.configuration_reprobe()
    );
    assert_eq!(before.poll(), after.poll());
    assert_eq!(before.shutdown_grace(), after.shutdown_grace());
    println!("Original and named-input configurations agree: {after:?}");

    let defaults = adapted::TransportTimeouts::default();
    assert_eq!(adapted::TransportTimeouts::builder().build(), defaults);
    let changed_io = adapted::TransportTimeouts::builder().io(io).build();
    assert_eq!(changed_io.io(), io);
    assert_eq!(changed_io.runtime(), defaults.runtime());
    println!("One checked group overrides the complete default group: {changed_io:?}");

    let rejected = adapted::TransportRuntimeTimeouts::builder()
        .redial(Duration::from_secs(31))
        .poll(Duration::from_millis(5))
        .shutdown_grace(Duration::from_millis(250))
        .build()
        .unwrap_err();
    println!("The original constructor still rejects an excessive redial: {rejected}");
    Ok(())
}
