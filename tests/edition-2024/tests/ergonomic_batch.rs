#![deny(warnings)]
//! Public contracts execute with this consumer configuration.

#[test]
fn borrowed_views_and_typed_updates_compose() {
    let input = String::from("borrowed");
    assert_eq!(
        ergonomics_edition_2024_fixture::ergonomic_batch::exercise(&input),
        Ok((6, 1, 8))
    );
}
