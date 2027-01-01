use super::Model;

struct Mixed;

impl first::Shape for Mixed {
    type Out = u8;
}

impl second::Shape for Mixed {
    type Out = u16;
}

#[test]
fn identical_type_spelling_keeps_each_crate_identity() {
    let forward = Model::<Mixed>::builder().first(7u8).second(513u16).build();
    let reverse = Model::<Mixed>::builder().second(1024u16).first(9u8).build();

    assert_eq!((forward.first, forward.second), (7u8, 513u16));
    assert_eq!((reverse.first, reverse.second), (9u8, 1024u16));
}
