struct InvalidBatch<'a> {
    original: &'a str,
    maximum: usize,
}

struct Batch<'a, T: ?Sized, const N: usize> {
    descriptor: (&'a T, &'a str),
    bytes: &'a [u8; N],
    attempts: u8,
}

#[ergonomics::builder]
impl<'a, T: ?Sized, const N: usize> Batch<'a, T, N>
where
    T: 'a,
{
    #[builder]
    fn checked(
        context: &'a T,
        payload: &'a [u8; N],
        label: &'a str,
        #[builder(default = 3)] retries: u8,
        #[builder(default = N)] maximum: usize,
    ) -> Result<Self, InvalidBatch<'a>> {
        if N > maximum || label.trim().is_empty() {
            return Err(InvalidBatch {
                original: label,
                maximum,
            });
        }
        Ok(Self {
            descriptor: (context, label.trim()),
            bytes: payload,
            attempts: retries,
        })
    }
}

#[test]
fn borrowed_generic_and_const_inputs_keep_identity_and_constructor_normalization() {
    struct Context(u8);
    let context = Context(7);
    let bytes = [1, 2, 3, 4];
    let label = String::from("  events  ");
    let batch = Batch::builder()
        .label(label.as_str())
        .payload(&bytes)
        .context(&context)
        .build()
        .ok()
        .expect("valid batch");

    assert!(std::ptr::eq(batch.descriptor.0, &context));
    assert_eq!(batch.descriptor.0 .0, 7);
    assert!(std::ptr::eq(batch.bytes, &bytes));
    assert_eq!(batch.descriptor.1, "events");
    assert_eq!(batch.attempts, 3);
}

#[test]
fn borrowed_errors_are_returned_without_debug_error_or_static_bounds() {
    let context = String::from("audit");
    let bytes = [9, 8, 7];
    let label = String::from(" borrowed ");
    let failure = Batch::<str, 3>::builder()
        .context(context.as_str())
        .payload(&bytes)
        .label(label.as_str())
        .maximum(2)
        .build()
        .err()
        .expect("size rejected");

    assert!(std::ptr::eq(failure.original, label.as_str()));
    assert_eq!(failure.maximum, 2);
}

#[test]
fn direct_constructor_and_builder_apply_the_same_checks() {
    let bytes = [1, 2];
    let direct = Batch::checked("context", &bytes, " tag ", 6, 2)
        .ok()
        .expect("direct call");
    let built = Batch::builder()
        .context("context")
        .payload(&bytes)
        .label(" tag ")
        .retries(6)
        .build()
        .ok()
        .expect("builder call");

    assert_eq!(direct.descriptor, built.descriptor);
    assert!(std::ptr::eq(direct.bytes, built.bytes));
    assert_eq!(direct.attempts, built.attempts);
    assert!(Batch::checked("context", &bytes, "   ", 6, 2).is_err());
    assert!(Batch::builder()
        .context("context")
        .payload(&bytes)
        .label("   ")
        .build()
        .is_err());
}
