#![forbid(dead_code)]

struct Opaque;

#[derive(ergonomics::Debug)]
#[debug(explicit)]
enum Borrowed<'a, T: ?Sized, const N: usize>
where
    T: 'a,
{
    #[debug(literal = "borrowed([redacted])")]
    Hidden {
        r#type: &'a T,
        __ergonomics_debug_formatter0: &'a [u8; N],
    },
    Native {
        #[debug(show)]
        __ergonomics_debug_field0: usize,
    },
}

#[test]
fn lifetimes_unsized_parameters_const_generics_and_hygienic_fields_survive() {
    let payload = [Opaque, Opaque];
    let bytes = [1, 2, 3];
    let value: Borrowed<'_, [Opaque], 3> = Borrowed::Hidden {
        r#type: &payload,
        __ergonomics_debug_formatter0: &bytes,
    };
    assert_eq!(format!("{value:#?}"), "borrowed([redacted])");
    if let Borrowed::Hidden {
        r#type,
        __ergonomics_debug_formatter0,
    } = value
    {
        assert_eq!(r#type.len(), 2);
        assert!(core::ptr::eq(__ergonomics_debug_formatter0, &bytes));
    }
    let native: Borrowed<'_, [Opaque], 3> = Borrowed::Native {
        __ergonomics_debug_field0: 4,
    };
    assert_eq!(
        format!("{native:?}"),
        "Native { __ergonomics_debug_field0: 4 }"
    );
    if let Borrowed::Native {
        __ergonomics_debug_field0,
    } = native
    {
        assert_eq!(__ergonomics_debug_field0, 4);
    }
}

#[derive(ergonomics::Debug)]
#[debug(bound())]
enum Recursive<T> {
    #[debug(literal = "leaf([redacted])")]
    Leaf(T),
    Branch(Box<Recursive<T>>),
}

#[test]
fn empty_bounds_keep_recursive_native_variants_without_payload_bounds() {
    let value = Recursive::Branch(Box::new(Recursive::Leaf(Opaque)));
    assert_eq!(format!("{value:?}"), "Branch(leaf([redacted]))");
    if let Recursive::Branch(leaf) = value {
        assert!(matches!(*leaf, Recursive::Leaf(Opaque)));
    }
}

trait Entry {
    type Value;
}

impl Entry for Opaque {
    type Value = u8;
}

#[derive(ergonomics::Debug)]
enum Associated<T: Entry> {
    #[debug(literal = "owner")]
    Owner(T),
    Value(T::Value),
}

#[test]
fn only_native_associated_field_types_contribute_debug_bounds() {
    let owner = Associated::Owner(Opaque);
    let value = Associated::<Opaque>::Value(7);
    assert_eq!(format!("{owner:?}"), "owner");
    assert_eq!(format!("{value:?}"), "Value(7)");
    if let Associated::Owner(payload) = owner {
        assert!(matches!(payload, Opaque));
    }
    if let Associated::Value(payload) = value {
        assert_eq!(payload, 7);
    }
}
