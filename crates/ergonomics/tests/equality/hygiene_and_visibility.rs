use super::hash_writes;
use std::collections::HashSet;
use std::marker::PhantomData;

mod shadowed {
    pub struct PartialEq;
    pub struct Eq;
    pub struct Hash;
    pub struct Hasher;

    #[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
    pub struct Raw {
        pub r#type: u8,
        pub r#match: core::marker::PhantomData<(PartialEq, Eq, Hash, Hasher)>,
    }
}

#[test]
fn raw_fields_and_shadowed_trait_names_keep_the_standard_traits() {
    let left = shadowed::Raw {
        r#type: 9,
        r#match: PhantomData,
    };
    let right = shadowed::Raw {
        r#type: 9,
        r#match: PhantomData,
    };
    assert!(left == right);
    assert_eq!(hash_writes(&left), hash_writes(&right));
}

mod hidden {
    #[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
    pub struct Key {
        text: String,
    }

    impl Key {
        pub fn new(value: &str) -> Self {
            Self {
                text: value.to_owned(),
            }
        }
    }
}

#[test]
fn private_fields_can_define_a_public_key_without_becoming_public() {
    let mut set = HashSet::new();
    assert!(set.insert(hidden::Key::new("private")));
    assert!(!set.insert(hidden::Key::new("private")));
    assert!(set.contains(&hidden::Key::new("private")));
}
