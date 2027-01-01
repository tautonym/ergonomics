use super::*;

#[test]
fn hash_uses_the_supplied_state_and_field_traits_in_order() {
    let file = expansion(
        "struct Key { first: A, second: B, third: C }",
        EqualityTrait::Hash,
    );
    let method = method(implementation(&file));
    assert_eq!(method.sig.ident, "hash");
    let signature = method.sig.to_token_stream().to_string();
    assert!(signature.contains("__ErgonomicsHasher0 : :: core :: hash :: Hasher"));
    assert!(signature.contains("__ergonomics_hasher0 : & mut __ErgonomicsHasher0"));
    let body = method.block.to_token_stream().to_string();
    for (field, ty) in [("first", "A"), ("second", "B"), ("third", "C")] {
        assert_eq!(
            body.matches(&format!(
                "< {ty} as :: core :: hash :: Hash > :: hash (& self . {field} , __ergonomics_hasher0)"
            ))
            .count(),
            1
        );
    }
    assert!(body.find("self . first").unwrap() < body.find("self . second").unwrap());
    assert!(body.find("self . second").unwrap() < body.find("self . third").unwrap());
    for absent in ["discriminant", "finish", "hash_slice", "build_hasher"] {
        assert!(!body.contains(absent));
    }
}

#[test]
fn enum_hash_prefixes_the_discriminant_then_borrows_the_active_payload() {
    let file = expansion(
        "enum Key { Unit, Tuple(A, B), Named { first: C, second: D } }",
        EqualityTrait::Hash,
    );
    let body = method(implementation(&file))
        .block
        .to_token_stream()
        .to_string();
    assert_eq!(body.matches("mem :: discriminant").count(), 1);
    assert!(body.contains(
        "< :: core :: mem :: Discriminant < Self > as :: core :: hash :: Hash > :: hash"
    ));
    assert!(body.find("mem :: discriminant").unwrap() < body.find("match self").unwrap());
    assert!(body.contains("& Self :: Unit => { }"));
    assert!(body.contains("& Self :: Tuple (ref __ergonomics_hash_field0"));
    assert!(body.contains("& Self :: Named { first : ref __ergonomics_hash_field2"));
    assert_eq!(body.matches(":: hash (").count(), 5);
    assert!(!body.contains("finish"));
}
