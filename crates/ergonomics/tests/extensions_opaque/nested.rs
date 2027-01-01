use std::fmt::Display;

struct Failure(String);

#[ergonomics::extension(SelectionExt)]
impl Vec<u8> {
    fn selected(
        self,
        failure: Option<Failure>,
    ) -> Result<Option<impl DoubleEndedIterator<Item = impl Display + Copy>>, Failure> {
        if let Some(failure) = failure {
            Err(failure)
        } else if self.is_empty() {
            Ok(None)
        } else {
            Ok(Some(self.into_iter()))
        }
    }
}

#[test]
fn recursive_nominal_and_associated_opaque_bounds_remain_usable() {
    let Ok(Some(mut output)) = vec![2, 3, 5].selected(None) else {
        panic!("expected values");
    };
    let last = output.next_back().unwrap();
    let copied = last;
    assert_eq!(format!("{last}:{copied}"), "5:5");
    assert_eq!(
        output.map(|value| value.to_string()).collect::<Vec<_>>(),
        ["2", "3"]
    );
}

#[test]
fn exact_nonclone_errors_survive_a_nested_opaque_success_type() {
    let reason = String::from("original error");
    let pointer = reason.as_ptr();
    let Err(failure) = vec![2].selected(Some(Failure(reason))) else {
        panic!("expected rejection");
    };
    assert_eq!(failure.0.as_ptr(), pointer);
    assert_eq!(failure.0, "original error");
}

#[test]
fn empty_results_do_not_require_an_error_or_an_opaque_value() {
    assert!(matches!(SelectionExt::selected(Vec::new(), None), Ok(None)));
}
