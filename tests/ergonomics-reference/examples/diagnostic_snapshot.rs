use ergonomics_reference::diagnostic_snapshot::Snapshot;

struct Payload(&'static str);

fn main() {
    let mut snapshot = Snapshot::new(
        "jobs",
        vec![Payload("private request")],
        "postgres://user:password@localhost/jobs",
    );
    snapshot.request_refresh();
    snapshot.insert(Payload("another private request"));

    println!("{snapshot:#?}");
    assert_eq!(snapshot.refresh_requests(), 1);
    let entries = snapshot.into_entries();
    assert_eq!(entries[0].0, "private request");
    assert_eq!(entries[1].0, "another private request");
}
