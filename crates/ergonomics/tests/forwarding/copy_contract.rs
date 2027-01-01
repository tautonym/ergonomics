struct View<'a>(&'a str);

impl Clone for View<'static> {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for View<'static> {}

struct Fields {
    value: View<'static>,
}

struct Owner {
    inner: Fields,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    fn value(&self) -> View<'_>;
}

#[test]
fn a_copy_leaf_can_coerce_to_an_output_without_a_copy_implementation() {
    let owner = Owner {
        inner: Fields {
            value: View("stored for the program lifetime"),
        },
    };
    let getter: for<'a> fn(&'a Owner) -> View<'a> = Owner::value;
    let view = getter(&owner);
    assert_eq!(view.0, "stored for the program lifetime");
    assert_eq!(owner.value().0, view.0);
}

#[repr(C, packed)]
struct Packed {
    tag: u8,
    value: u32,
}

struct PackedOwner {
    inner: Packed,
}

#[ergonomics::forward(fields = inner, copy)]
impl PackedOwner {
    const fn value(&self) -> u32;

    const fn tag(&self) -> u8;
}

const PACKED: PackedOwner = PackedOwner {
    inner: Packed {
        tag: 1,
        value: 0x1234_5678,
    },
};
const OBSERVED: u32 = PACKED.value();

#[test]
fn packed_scalars_are_copied_without_creating_an_unaligned_reference() {
    let getter: fn(&PackedOwner) -> u32 = PackedOwner::value;
    assert_eq!(OBSERVED, 0x1234_5678);
    let owner = PackedOwner {
        inner: Packed {
            tag: 2,
            value: 0x89ab_cdef,
        },
    };
    assert_eq!(getter(&owner), 0x89ab_cdef);
    assert_eq!(owner.tag(), 2);
}
