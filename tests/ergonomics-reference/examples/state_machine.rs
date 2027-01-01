use ergonomics_reference::state_machine::{
    Command, Condition, Delete, Key, Payload, Put, StateMachine,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key: Key = "orders/42".parse()?;
    let mut state = StateMachine::default();

    let written = state
        .apply(Command::Put(
            Put::builder()
                .key(key.clone())
                .payload(Payload::new(b"pending".to_vec())?)
                .condition(Condition::Absent)
                .build(),
        ))?
        .try_into_written()
        .expect("put writes a record");
    let original_revision = written.revision();
    let snapshot = state.snapshot();
    println!("Created {key} at revision {original_revision}");

    let written = state
        .apply(Command::Put(
            Put::builder()
                .key(key.clone())
                .payload(Payload::new(b"shipped".to_vec())?)
                .condition(Condition::At(original_revision))
                .build(),
        ))?
        .try_into_written()
        .expect("put writes a record");
    let current_revision = written.revision();
    assert_eq!(state.get(&key).unwrap().payload().as_ref(), b"shipped");
    assert_eq!(snapshot.get(&key).unwrap().payload().as_ref(), b"pending");
    println!("Updated {key} at revision {current_revision}; snapshot still holds pending");

    let stale = Command::Delete(
        Delete::builder()
            .key(key.clone())
            .condition(Condition::At(original_revision))
            .build(),
    );
    let rejected = state
        .apply(stale)
        .expect_err("a stale revision must reject");
    assert_eq!(state.revision(), current_revision);
    assert!(rejected.command().is_delete());
    println!("Rejected stale command: {rejected}");

    let deleted = state
        .apply(Command::Delete(
            Delete::builder()
                .key(key)
                .condition(Condition::At(current_revision))
                .build(),
        ))?
        .try_into_deleted()
        .expect("the key exists");
    assert_eq!(
        deleted.previous().as_ref().unwrap().payload().as_ref(),
        b"shipped"
    );
    assert!(state.is_empty());
    assert_eq!(snapshot.len(), 1);
    println!(
        "Deleted at revision {}; independent snapshot retains one record",
        deleted.revision()
    );
    Ok(())
}
