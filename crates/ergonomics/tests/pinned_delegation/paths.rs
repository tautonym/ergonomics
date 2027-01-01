use core::pin::Pin as Borrowed;

type Held<T> = Borrowed<T>;

struct Inner(u8);
impl Inner {
    fn r#type(self: Held<&Self>) -> u8 {
        self.get_ref().0
    }
    fn pass<T, const N: usize>(self: Borrowed<&mut Self>, target: [T; N]) -> [T; N] {
        self.get_mut().0 += 1;
        target
    }
    fn value_mut(self: Borrowed<&mut Self>) -> &mut u8 {
        &mut self.get_mut().0
    }
}
struct Handle {
    inner: Inner,
    projects: usize,
}
trait SharedProjection {
    fn project(self: Held<&Self>) -> Held<&Inner>;
}
impl SharedProjection for Handle {
    fn project(self: Held<&Self>) -> Held<&Inner> {
        Borrowed::new(&self.get_ref().inner)
    }
}
fn project<const N: usize>(receiver: Borrowed<&mut Handle>) -> Borrowed<&mut Inner> {
    let receiver = receiver.get_mut();
    receiver.projects += N;
    Borrowed::new(&mut receiver.inner)
}

#[ergonomics::delegate(to = missing)]
impl Handle {
    #[delegate(project = <Self as SharedProjection>::project, method = r#type)]
    fn kind(self: Held<&Self>) -> u8;

    #[delegate(project = project::<7>)]
    fn pass<T, const N: usize>(mut self: core::pin::Pin<&mut Self>, target: [T; N]) -> [T; N];

    #[delegate(project = project::<1>)]
    fn value_mut<'a>(self: Borrowed<&'a mut Self>) -> &'a mut u8;
}

#[test]
fn qualified_projection_and_receiver_alias_preserve_method_aliases() {
    let value = Handle {
        inner: Inner(4),
        projects: 0,
    };
    assert_eq!(Borrowed::new(&value).kind(), 4);
}

#[test]
fn generic_projection_and_method_arguments_are_inferred_or_forwarded() {
    let mut value = Handle {
        inner: Inner(4),
        projects: 0,
    };
    let item = Box::new(31);
    let pointer = &*item as *const i32;
    let [item] = Borrowed::new(&mut value).pass::<Box<i32>, 1>([item]);
    assert_eq!(&*item as *const i32, pointer);
    assert_eq!((value.inner.0, value.projects), (5, 7));
}

#[test]
fn named_mutable_receiver_lifetime_can_return_a_mutable_borrow() {
    let mut value = Handle {
        inner: Inner(4),
        projects: 0,
    };
    *Borrowed::new(&mut value).value_mut() = 11;
    assert_eq!((value.inner.0, value.projects), (11, 1));
}
