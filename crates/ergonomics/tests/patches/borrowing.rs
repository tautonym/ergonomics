#[derive(ergonomics::Patch)]
struct Borrowed<'stored, T: ?Sized> {
    #[patch]
    label: &'stored str,
    #[patch]
    view: &'stored T,
    retained: &'stored [u8],
}

#[test]
fn unsized_payloads_keep_the_authored_stored_lifetime_and_addresses() {
    let old = String::from("old");
    let incoming = String::from("incoming");
    let label = String::from("label");
    let retained = vec![1_u8, 2, 3];
    let value = BorrowedPatch::<str>::new()
        .label(&label)
        .view(&incoming)
        .apply(Borrowed {
            label: &old,
            view: &old,
            retained: &retained,
        });
    assert_eq!(value.label.as_ptr(), label.as_ptr());
    assert_eq!(value.view.as_ptr(), incoming.as_ptr());
    assert_eq!(value.retained.as_ptr(), retained.as_ptr());
    assert_eq!(value.view, "incoming");
}

#[test]
fn an_explicit_apply_signature_keeps_the_owner_and_patch_generic_types() {
    type Apply = fn(BorrowedPatch<'static, str>, Borrowed<'static, str>) -> Borrowed<'static, str>;
    let apply: Apply = BorrowedPatch::apply;
    let value = apply(
        BorrowedPatch::new().view("new"),
        Borrowed {
            label: "label",
            view: "old",
            retained: b"bytes",
        },
    );
    assert_eq!(
        (value.label, value.view, value.retained),
        ("label", "new", &b"bytes"[..])
    );
}

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = &'stored str)]
struct CheckedBorrowed<'stored> {
    #[patch]
    bytes: &'stored [u8],
    maximum: usize,
    rejection: &'stored str,
}

impl<'stored> CheckedBorrowed<'stored> {
    fn validate(&self) -> Result<(), &'stored str> {
        if self.bytes.len() <= self.maximum {
            Ok(())
        } else {
            Err(self.rejection)
        }
    }
}

fn reject_borrowed<'stored>(
    owner: CheckedBorrowed<'stored>,
    incoming: &'stored [u8],
) -> CheckedBorrowedPatchError<'stored, &'stored str> {
    CheckedBorrowedPatch::new()
        .bytes(incoming)
        .try_apply(owner)
        .err()
        .expect("oversized incoming bytes")
}

#[test]
fn borrowed_errors_and_recovered_values_outlive_the_validation_call() {
    let old = vec![1_u8];
    let incoming = vec![1_u8, 2, 3];
    let message = String::from("too many bytes");
    let rejected = reject_borrowed(
        CheckedBorrowed {
            bytes: &old,
            maximum: 1,
            rejection: &message,
        },
        &incoming,
    );
    assert_eq!(rejected.error().as_ptr(), message.as_ptr());
    assert_eq!(rejected.original().bytes.as_ptr(), old.as_ptr());
    let (mut original, patch, error) = rejected.into_parts();
    assert_eq!(error.as_ptr(), message.as_ptr());
    original.maximum = 3;
    let accepted = patch
        .try_apply(original)
        .expect("retry the same borrowed request");
    assert_eq!(accepted.bytes.as_ptr(), incoming.as_ptr());
}

#[derive(ergonomics::Patch)]
struct Exclusive<'a> {
    #[patch]
    bytes: &'a mut [u8],
    label: &'a str,
}

#[test]
fn exclusive_references_move_without_cloning_or_changing_the_referents() {
    let mut old = [1_u8, 2];
    let mut incoming = [3_u8, 4];
    {
        let original = Exclusive {
            bytes: &mut old,
            label: "retained",
        };
        let updated = ExclusivePatch::new().bytes(&mut incoming).apply(original);
        assert_eq!(updated.label, "retained");
        updated.bytes[0] = 9;
    }
    assert_eq!(old, [1, 2]);
    assert_eq!(incoming, [9, 4]);
}
