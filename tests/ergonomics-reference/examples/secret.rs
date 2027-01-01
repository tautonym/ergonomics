use ergonomics_reference::secret::Secret;

struct Credential(String);

fn main() {
    let secret = Secret::new(Credential("example-token".into()));
    println!("credential: {secret:?}");
    assert_eq!(secret.expose().0, "example-token");

    let owned = Secret::new([Credential("first".into()), Credential("second".into())]);
    let borrowed: &Secret<[Credential]> = &owned;
    println!("credential collection: {borrowed:#?}");
    assert_eq!(borrowed.expose().len(), 2);
}
