use super::{cloned, copied};
use std::marker::PhantomData;

struct InherentClone(u8);

impl InherentClone {
    fn clone(&self) -> u8 {
        self.0 + 100
    }
}

impl Clone for InherentClone {
    fn clone(&self) -> Self {
        Self(self.0)
    }
}

#[derive(ergonomics::Clone)]
struct UsesTrait(InherentClone);

#[test]
fn field_clone_uses_the_trait_even_when_an_inherent_method_has_the_same_name() {
    let value = UsesTrait(InherentClone(7));
    assert_eq!(value.0.clone(), 107);
    assert_eq!(cloned(&value).0 .0, 7);
}

mod shadowed {
    pub struct Clone;
    pub struct Copy;

    #[derive(ergonomics::Clone, ergonomics::Copy)]
    pub struct Raw {
        pub r#type: u8,
        pub r#match: core::marker::PhantomData<Clone>,
        pub r#async: core::marker::PhantomData<Copy>,
    }
}

#[test]
fn raw_fields_and_shadowed_trait_names_keep_the_standard_traits() {
    let original = shadowed::Raw {
        r#type: 9,
        r#match: PhantomData,
        r#async: PhantomData,
    };
    let another = cloned(&original);
    let (first, second) = copied(original);
    assert_eq!(another.r#type, 9);
    assert_eq!(first.r#type, second.r#type);
}

mod hidden {
    #[derive(ergonomics::Clone)]
    pub struct Secret {
        text: String,
    }

    impl Secret {
        pub fn new(text: &str) -> Self {
            Self {
                text: text.to_owned(),
            }
        }

        pub fn text(&self) -> &str {
            &self.text
        }
    }
}

#[test]
fn private_fields_do_not_prevent_a_public_standard_clone_implementation() {
    let value = hidden::Secret::new("private");
    let another = cloned(&value);
    assert_eq!(another.text(), value.text());
}
