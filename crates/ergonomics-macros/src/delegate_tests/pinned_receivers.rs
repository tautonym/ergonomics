use super::*;

#[test]
fn borrowed_pin_shapes_accept_aliases_without_trusting_their_names() {
    for receiver in [
        "Pin<&Self>",
        "core::pin::Pin<&mut Self>",
        "::std::pin::Pin<&'a Self>",
        "Pinned<&'a mut Self>",
        "Box<&mut Self>",
    ] {
        let output = method(&format!(
            "impl Owner {{ #[delegate(project = Self::project)] fn poll<'a>(self: {receiver}); }}"
        ));
        assert!(compact(&output.sig).contains(&receiver.replace(' ', "")));
        assert!(compact(output.block).contains("::core::pin::Pin<"));
    }
}

#[test]
fn projection_is_required_for_each_typed_borrowed_receiver() {
    for helper in ["", "#[delegate(method = poll_inner)]"] {
        rejected(
            "to = inner",
            &format!("impl Owner {{ {helper} fn poll(self: Pin<&mut Self>); }}"),
            "pinned delegate receivers require #[delegate(project = path)]",
        );
    }
}

#[test]
fn projection_does_not_change_ordinary_receiver_rules() {
    for receiver in ["self", "mut self", "&self", "&mut self", "&'a self"] {
        rejected(
            "to = inner",
            &format!(
                "impl Owner {{ #[delegate(project = Self::project)] fn poll<'a>({receiver}); }}"
            ),
            "delegate project requires a borrowed Pin receiver",
        );
    }
}

#[test]
fn owned_pins_hidden_reference_aliases_and_non_self_referents_are_rejected() {
    for receiver in [
        "Self",
        "&Self",
        "Box<Self>",
        "Pin<Box<Self>>",
        "Pin<Self>",
        "Pin<&mut Inner>",
        "Pin<&mut crate::Self>",
        "Pin<&mut <Owner as Trait>::Self>",
        "Pinned<'a, Self>",
        "Pin<&mut Self, Extra>",
        "Pin<(&mut Self)>",
        "*mut Self",
        "receiver_type!()",
    ] {
        rejected(
            "to = inner",
            &format!(
                "impl Owner {{ #[delegate(project = Self::project)] fn poll<'a>(self: {receiver}); }}"
            ),
            "borrowed Pin receiver with #[delegate(project = path)]",
        );
    }
}

#[test]
fn pinned_binding_mutability_is_removed_but_reference_mutability_survives() {
    let output = method(
        "impl Owner { #[delegate(project = Self::project)] fn poll(mut self: Pin<&mut Self>); }",
    );
    assert_eq!(compact(output.sig.inputs), "self:Pin<&mutSelf>");
    assert!(compact(output.block).contains("Pin<&mutSelf>>(self)"));
}
