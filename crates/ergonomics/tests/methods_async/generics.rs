use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use super::support::{finish, SuspendOnce};

struct Channel(u16);

struct Nonclone(String);

#[ergonomics::method(name = apply)]
async fn transform<T, U, const N: usize>(
    channel: &Channel,
    value: T,
    transform: impl FnOnce(T) -> U,
) -> (U, [u16; N]) {
    SuspendOnce::new().await;
    (transform(value), [channel.0; N])
}

#[ergonomics::method]
async fn markers<const FLAG: bool, const MARK: char>(channel: &Channel) -> (bool, char, u16) {
    SuspendOnce::new().await;
    (FLAG, MARK, channel.0)
}

#[ergonomics::method]
async fn extract<'value, T: ?Sized>(_channel: &Channel, value: &'value T) -> &'value T {
    SuspendOnce::new().await;
    value
}

#[ergonomics::method]
async fn close(channel: Channel) -> u16 {
    SuspendOnce::new().await;
    channel.0
}

#[ergonomics::method]
async fn local(channel: &Channel, value: Rc<Cell<u16>>) -> Rc<Cell<u16>> {
    SuspendOnce::new().await;
    value.set(value.get() + channel.0);
    value
}

fn require_send<F: Future + Send + 'static>(future: F) -> F {
    future
}

#[test]
fn method_type_const_and_argument_impl_trait_forward_without_extra_bounds() {
    let channel = Channel(7);
    let captured = Nonclone(String::from("suffix"));
    let method = finish(
        channel.apply::<_, _, 3>(Nonclone(String::from("prefix")), |value| {
            Nonclone(value.0 + &captured.0)
        }),
    );
    let direct = finish(transform::<_, _, 3>(
        &channel,
        Nonclone(String::from("prefix")),
        |value| Nonclone(value.0 + "suffix"),
    ));
    assert_eq!(method.0 .0, direct.0 .0);
    assert_eq!(method.1, [7; 3]);
    assert_eq!(method.1, direct.1);
}

#[test]
fn noninteger_const_arguments_are_forwarded_with_their_identity() {
    let channel = Channel(11);
    assert_eq!(finish(channel.markers::<true, 'x'>()), (true, 'x', 11));
    assert_eq!(
        finish(channel.markers::<false, 'y'>()),
        finish(markers::<false, 'y'>(&channel))
    );
}

#[test]
fn unsized_nonstatic_arguments_keep_their_authored_borrows() {
    let channel = Channel(7);
    let value = String::from("local text");
    let method = finish(channel.extract::<str>(&value));
    let direct = finish(extract::<str>(&channel, &value));
    assert!(std::ptr::eq(method, direct));
    assert_eq!(method.as_ptr(), value.as_ptr());
}

#[test]
fn suitable_owned_futures_remain_send_and_static() {
    assert_eq!(finish(require_send(Channel(9).close())), 9);
    assert_eq!(finish(require_send(close(Channel(11)))), 11);
}

#[test]
fn non_send_argument_is_accepted_and_retained_across_pending() {
    let channel = Channel(7);
    let value = Rc::new(Cell::new(1));
    let method = finish(channel.local(Rc::clone(&value)));
    assert!(Rc::ptr_eq(&method, &value));
    assert_eq!(value.get(), 8);
    let direct = finish(local(&channel, Rc::clone(&value)));
    assert!(Rc::ptr_eq(&direct, &value));
    assert_eq!(value.get(), 15);
}

struct LocalOwner(Rc<Cell<u8>>);

#[ergonomics::method]
async fn bump(owner: &LocalOwner) -> u8 {
    SuspendOnce::new().await;
    owner.0.set(owner.0.get() + 1);
    owner.0.get()
}

#[test]
fn non_sync_owner_is_accepted_on_local_future() {
    let owner = LocalOwner(Rc::new(Cell::new(0)));
    assert_eq!(finish(owner.bump()), 1);
    assert_eq!(finish(bump(&owner)), 2);
}

trait Read {
    fn read(&self) -> u8;
}

impl Read for Nonclone {
    fn read(&self) -> u8 {
        self.0.len() as u8
    }
}

#[ergonomics::method]
async fn bounded<T>(channel: &Channel, value: T) -> u16
where
    T: Read,
{
    SuspendOnce::new().await;
    channel.0 + u16::from(value.read())
}

#[test]
fn written_where_bound_is_preserved_without_clone_or_send_requirements() {
    let channel = Channel(4);
    assert_eq!(finish(channel.bounded(Nonclone(String::from("test")))), 8);
    assert_eq!(finish(bounded(&channel, Nonclone(String::from("test")))), 8);
}
