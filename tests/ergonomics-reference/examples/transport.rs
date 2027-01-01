use ergonomics_reference::transport::{
    prepare_frame_builder, ConnectionPlan, FrameError, TransportOptions,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = TransportOptions::default()
        .with_max_frame_bytes(32)
        .with_max_buffered_bytes(48);
    let plan = ConnectionPlan::builder()
        .endpoint("127.0.0.1:7000".parse()?)
        .options(options)
        .build()?;

    let first_payload = b"first".to_vec();
    let first = prepare_frame_builder()
        .plan(&plan)
        .payload(&first_payload)
        .label("append")
        .call()?;
    let second = prepare_frame_builder()
        .plan(&plan)
        .payload(b"second")
        .queued_bytes(first.buffered_bytes())
        .call()?;
    assert_eq!(second.buffered_bytes(), 43);
    assert!(core::ptr::eq(first.payload(), first_payload.as_slice()));
    println!("Accepted two frames: {second}");

    let blocked = prepare_frame_builder()
        .plan(&plan)
        .payload(&first_payload)
        .queued_bytes(second.buffered_bytes())
        .call();
    match blocked {
        Err(FrameError::QueueFull {
            queued,
            requested,
            capacity,
        }) => println!(
            "Backpressure: {queued} queued + {requested} requested exceeds {capacity} bytes"
        ),
        result => panic!("expected backpressure, got {result:?}"),
    }

    // The caller accounts for completion before planning a retry.
    let remaining = second.buffered_bytes() - first.wire_bytes();
    let retry = prepare_frame_builder()
        .plan(&plan)
        .payload(&first_payload)
        .queued_bytes(remaining)
        .maybe_label(None)
        .call()?;
    assert_eq!(retry.buffered_bytes(), 43);
    assert_eq!(retry.label(), None);
    println!("After one completion, retry accepted: {retry}");
    Ok(())
}
