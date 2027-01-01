//! Call parity scenarios.

use super::*;

#[test]
fn direct_and_named_calls_share_policy_and_result_semantics() {
    let topic = topic();
    let records = [delivery(20, b"a"), delivery(21, b"b")];
    let direct = process_batch(
        &topic,
        &records,
        20_u64.into(),
        |_: &Delivery<'_>| Decision::Ack,
        ConsumerOptions::default().with_max_records(1),
    )
    .unwrap();
    let named = process_batch_builder()
        .handler(|_: &Delivery<'_>| Decision::Ack)
        .from_offset(20_u64)
        .options(ConsumerOptions::default().with_max_records(1))
        .records(&records)
        .topic(&topic)
        .call()
        .unwrap();

    assert_eq!(direct.next_offset(), named.next_offset());
    assert_eq!(direct.handled(), named.handled());
    assert_eq!(direct.handled_bytes(), named.handled_bytes());
    assert!(direct.status().is_limited() && named.status().is_limited());
    assert!(std::ptr::eq(direct.remaining(), named.remaining()));
}
