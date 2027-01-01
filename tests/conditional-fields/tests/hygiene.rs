#[test]
fn generated_paths_work_without_an_implicit_prelude() {
    assert_eq!(
        ergonomics_conditional_fixture::hygiene::exercise(),
        (7, true)
    );
}
