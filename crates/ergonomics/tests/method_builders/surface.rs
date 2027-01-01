use std::panic::Location;

struct First;
struct Second;

#[ergonomics::builder]
impl First {
    #[builder]
    fn read(&self, value: u8) -> u8 {
        value
    }
}
#[ergonomics::builder]
impl Second {
    #[builder]
    fn read(&self, value: u8) -> u8 {
        value + 1
    }
}

#[test]
fn different_owners_can_use_the_same_method_name() {
    assert_eq!(First.read_builder().value(1).call(), 1);
    assert_eq!(Second.read_builder().value(1).call(), 2);
}

struct Surface;
#[ergonomics::builder]
impl Surface {
    const SCALE: u8 = 2;

    #[builder]
    fn r#match(&self, r#type: u8) -> u8 {
        r#type * Self::SCALE
    }

    #[builder]
    #[track_caller]
    fn location(&self) -> &'static Location<'static> {
        Location::caller()
    }

    fn handwritten(&self) -> u8 {
        7
    }
}

#[test]
fn raw_names_and_retained_items_work_normally() {
    assert_eq!(Surface.match_builder().r#type(4).call(), 8);
    assert_eq!(Surface.handwritten(), 7);
}

#[test]
fn synchronous_track_caller_reports_the_completion_call() {
    let expected = line!() + 1;
    let location = Surface.location_builder().call();
    assert_eq!(location.file(), file!());
    assert_eq!(location.line(), expected);
}
