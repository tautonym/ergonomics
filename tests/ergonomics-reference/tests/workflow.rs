#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::consumer::{
    process_batch_builder, ConsumerError, Decision, Delivery, Topic,
};
use ergonomics_reference::state_machine::{Command, Condition, Key, Payload, Put, StateMachine};
use ergonomics_reference::transport::{prepare_frame_builder, ConnectionPlan};

// Storing a borrowed delivery makes the ownership change explicit at this
// boundary. The transport and consumer keep borrowing the caller's buffers.
fn store_delivery(state: &mut StateMachine, key: &Key, delivery: &Delivery<'_>) {
    let condition = state
        .get(key)
        .map_or(Condition::Absent, |record| Condition::At(record.revision()));
    let request = Put::builder()
        .key(key.clone())
        .payload(Payload::new(delivery.payload().to_vec()).unwrap())
        .condition(condition)
        .build();
    state.apply(Command::Put(request)).unwrap();
}

#[test]
fn a_retry_keeps_the_applied_prefix_and_resumes_without_skipping_later_writes() {
    let topic: Topic = "config.changes".parse().unwrap();
    let key: Key = "settings/retry".parse().unwrap();
    let buffers = [b"3".to_vec(), b"5".to_vec(), b"8".to_vec()];
    let plan = ConnectionPlan::builder()
        .endpoint("127.0.0.1:7000".parse().unwrap())
        .build()
        .unwrap();
    let frames: Vec<_> = buffers
        .iter()
        .map(|buffer| {
            prepare_frame_builder()
                .plan(&plan)
                .payload(buffer)
                .call()
                .unwrap()
        })
        .collect();
    let records = [
        Delivery::builder()
            .offset(10_u64)
            .payload(frames[0].payload())
            .build()
            .unwrap(),
        Delivery::builder()
            .offset(11_u64)
            .payload(frames[1].payload())
            .build()
            .unwrap(),
        Delivery::builder()
            .offset(12_u64)
            .payload(frames[2].payload())
            .build()
            .unwrap(),
    ];
    let mut state = StateMachine::default();
    let mut visited = Vec::new();

    let paused = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(10_u64)
        .handler(|delivery: &Delivery<'_>| {
            visited.push(delivery.offset().into_inner());
            if delivery.offset().into_inner() == 11 {
                return Decision::Retry("writer temporarily busy".into());
            }
            store_delivery(&mut state, &key, delivery);
            Decision::Ack
        })
        .call()
        .unwrap();

    assert_eq!(visited, [10, 11]);
    assert_eq!(paused.next_offset().into_inner(), 11);
    assert_eq!(paused.remaining().len(), 2);
    assert_eq!(state.revision().into_inner(), 1);
    assert_eq!(state.get(&key).unwrap().payload().as_ref(), b"3");
    let prefix_snapshot = state.snapshot();

    // Replace the failed head with the explicit next attempt. Keep the later
    // suffix unchanged; replaying the whole batch would repeat an accepted write.
    let retry = paused.status().as_retry().unwrap();
    let resumed = [retry.redelivery(), records[2]];
    assert_eq!(resumed[0].attempt(), 2);
    let completed = process_batch_builder()
        .topic(&topic)
        .records(&resumed)
        .from_offset(paused.next_offset())
        .handler(|delivery: &Delivery<'_>| {
            visited.push(delivery.offset().into_inner());
            store_delivery(&mut state, &key, delivery);
            Decision::Ack
        })
        .call()
        .unwrap();

    assert!(completed.status().is_complete());
    assert_eq!(completed.next_offset().into_inner(), 13);
    assert!(completed.remaining().is_empty());
    assert!(completed.dead_letters().is_empty());
    assert_eq!(visited, [10, 11, 11, 12]);
    assert_eq!(state.revision().into_inner(), 3);
    assert_eq!(state.get(&key).unwrap().payload().as_ref(), b"8");
    assert_eq!(prefix_snapshot.revision().into_inner(), 1);
    assert_eq!(prefix_snapshot.get(&key).unwrap().payload().as_ref(), b"3");
    assert_eq!(buffers, [b"3".to_vec(), b"5".to_vec(), b"8".to_vec()]);
}

#[test]
fn malformed_batch_metadata_is_rejected_before_any_state_transition() {
    let topic: Topic = "config.changes".parse().unwrap();
    let key: Key = "settings/retry".parse().unwrap();
    let records = [
        Delivery::builder()
            .offset(10_u64)
            .payload(b"3")
            .build()
            .unwrap(),
        Delivery::builder()
            .offset(12_u64)
            .payload(b"8")
            .build()
            .unwrap(),
    ];
    let mut state = StateMachine::default();
    let before = state.snapshot();
    let mut calls = 0;

    let error = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(10_u64)
        .handler(|delivery: &Delivery<'_>| {
            calls += 1;
            store_delivery(&mut state, &key, delivery);
            Decision::Ack
        })
        .call()
        .unwrap_err();

    assert_eq!(
        error,
        ConsumerError::OffsetMismatch {
            index: 1,
            expected: 11_u64.into(),
            actual: 12_u64.into(),
        },
    );
    assert_eq!(calls, 0);
    assert_eq!(state.snapshot(), before);
}
