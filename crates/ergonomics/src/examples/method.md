Make a free function callable as a method on a local type.

## Shared, mutable, and consuming receivers

```rust
mod playlists {
    #[derive(Default)]
    pub struct Playlist(Vec<String>);

    #[ergonomics::method]
    pub fn add(playlist: &mut Playlist, title: impl Into<String>) {
        playlist.0.push(title.into());
    }

    #[ergonomics::method]
    pub fn tracks(playlist: &Playlist) -> &[String] {
        &playlist.0
    }

    #[ergonomics::method(name = into_tracks)]
    pub fn take_tracks(playlist: Playlist) -> Vec<String> {
        playlist.0
    }
}

let mut playlist = playlists::Playlist::default();
playlists::add(&mut playlist, "First");
playlist.add("Second");
assert_eq!(playlist.tracks(), &["First", "Second"]);
assert_eq!(playlist.into_tracks(), vec!["First", "Second"]);
```

## Tie the returned borrow to the receiver

```rust
mod catalog {
    pub struct Label(pub String);

    #[ergonomics::method]
    pub fn matching<'label>(label: &'label Label, wanted: &str) -> Option<&'label str> {
        (label.0 == wanted).then_some(label.0.as_str())
    }
}

let label = catalog::Label("audit".into());
let found = {
    let temporary = String::from("audit");
    label.matching(&temporary).unwrap()
};
assert_eq!(found, "audit");
let exact: for<'a, 'b> fn(&'a catalog::Label, &'b str) -> Option<&'a str> =
    catalog::Label::matching;
assert_eq!(exact(&label, "audit"), Some(found));
```

## Poll an async method

```rust
use core::future::Future;
use core::task::{Context, Poll, Waker};

mod progress {
    pub struct Counter(pub usize);

    #[ergonomics::method]
    pub async fn advance<F>(counter: &mut Counter, ready: F) -> usize
    where
        F: core::future::Future<Output = ()>,
    {
        ready.await;
        counter.0 += 1;
        counter.0
    }
}

let mut counter = progress::Counter(0);
let mut context = Context::from_waker(Waker::noop());
{
    let mut direct = core::pin::pin!(progress::advance(&mut counter, core::future::ready(())));
    assert_eq!(direct.as_mut().poll(&mut context), Poll::Ready(1));
}
{
    let mut method = core::pin::pin!(counter.advance(core::future::ready(())));
    assert_eq!(method.as_mut().poll(&mut context), Poll::Ready(2));
}
assert_eq!(counter.0, 2);
```

## Separate owner and method type parameters

```rust
mod records {
    pub struct Record<T>(pub T);

    #[ergonomics::method]
    pub fn value<T>(record: &Record<T>) -> &T {
        &record.0
    }

    #[ergonomics::method]
    pub fn map<T, U>(record: Record<T>, transform: impl FnOnce(T) -> U) -> U {
        transform(record.0)
    }
}

let record = records::Record(String::from("audit"));
assert_eq!(record.value(), "audit");
assert_eq!(record.map::<usize>(|text| text.len()), 5);
assert_eq!(records::map::<_, usize>(records::Record("events"), str::len), 6);
```

## Use a lifetime and a const generic on the owner

```rust
mod windows {
    pub struct Window<'data, T, const N: usize>(pub &'data [T; N]);

    #[ergonomics::method]
    pub const fn items<'data, T, const N: usize>(
        window: Window<'data, T, N>,
    ) -> &'data [T; N] {
        window.0
    }
}

const VALUES: [u8; 3] = [2, 4, 6];
const VIEW: &[u8; 3] = windows::Window(&VALUES).items();
assert_eq!(VIEW, &[2, 4, 6]);
```

## Return an iterator

```rust
mod logs {
    pub struct Log {
        pub offsets: Vec<u64>,
    }

    #[ergonomics::method]
    pub fn at_or_after(log: &Log, minimum: u64)
        -> impl DoubleEndedIterator<Item = &u64> + '_
    {
        log.offsets.iter().filter(move |offset| **offset >= minimum)
    }
}

let log = logs::Log { offsets: vec![4, 7, 12] };
assert_eq!(log.at_or_after(7).copied().collect::<Vec<_>>(), [7, 12]);
assert_eq!(logs::at_or_after(&log, 7).next_back(), Some(&12));
```

