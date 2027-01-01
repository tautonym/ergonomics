use std::fmt::Display;

struct Catalog {
    values: Vec<u8>,
    reject: bool,
}

struct Failure(String);

#[ergonomics::method]
fn selected(
    catalog: Catalog,
    failure: Failure,
) -> Result<Option<impl DoubleEndedIterator<Item = impl Display + Copy>>, Failure> {
    if catalog.reject {
        Err(failure)
    } else if catalog.values.is_empty() {
        Ok(None)
    } else {
        Ok(Some(catalog.values.into_iter()))
    }
}

#[test]
fn nested_nominal_and_associated_opaque_outputs_keep_their_bounds() {
    let Ok(Some(mut values)) = Catalog {
        values: vec![2, 3, 5],
        reject: false,
    }
    .selected(Failure("unused".into())) else {
        panic!("expected values");
    };
    let last = values.next_back().unwrap();
    let copied = last;
    assert_eq!(format!("{last}:{copied}"), "5:5");
    let remaining = values.map(|value| value.to_string()).collect::<Vec<_>>();
    assert_eq!(remaining, ["2", "3"]);
}

#[test]
fn empty_nested_results_remain_distinct_from_rejection() {
    let output = selected(
        Catalog {
            values: vec![],
            reject: false,
        },
        Failure("unused".into()),
    );
    assert!(matches!(output, Ok(None)));
}

#[test]
fn the_exact_nonclone_error_survives_the_opaque_success_branch() {
    let reason = String::from("retained error");
    let pointer = reason.as_ptr();
    let Err(failure) = Catalog {
        values: vec![1],
        reject: true,
    }
    .selected(Failure(reason)) else {
        panic!("expected the original error");
    };
    assert_eq!(failure.0.as_ptr(), pointer);
    assert_eq!(failure.0, "retained error");
}
