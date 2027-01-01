use core::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn owned_catalogs_and_reverse_lookup_preserve_drop_effects_without_cloning() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    #[derive(ergonomics::EnumCode)]
    #[code(catalog)]
    enum Tracked {
        #[code("first")]
        First,
        #[code("second")]
        Second,
    }

    impl Drop for Tracked {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    const INITIAL: [Tracked; 2] = Tracked::ALL;
    const SELECTED: Option<Tracked> = Tracked::from_index(1);
    const COUNTS: [u8; Tracked::COUNT] = [0; Tracked::COUNT];

    let first = INITIAL;
    let second = Tracked::ALL;
    assert_eq!(COUNTS, [0, 0]);
    assert_eq!(first[0].index(), 0);
    assert_eq!(first[1].index(), 1);
    assert_eq!(second[0].as_str(), "first");
    assert_eq!(DROPS.load(Ordering::SeqCst), 0);

    assert!(Tracked::from_index(Tracked::COUNT).is_none());
    assert!(Tracked::from_index(usize::MAX).is_none());
    assert_eq!(DROPS.load(Ordering::SeqCst), 0);

    drop(first);
    assert_eq!(DROPS.load(Ordering::SeqCst), 2);
    drop(second);
    assert_eq!(DROPS.load(Ordering::SeqCst), 4);

    let value = SELECTED.unwrap();
    let read: fn(&Tracked) -> usize = Tracked::index;
    assert_eq!(read(&value), 1);
    assert_eq!(value.as_str(), "second");
    assert_eq!(DROPS.load(Ordering::SeqCst), 4);
    drop(value);
    assert_eq!(DROPS.load(Ordering::SeqCst), 5);
}

#[test]
fn partial_catalog_iteration_drops_only_owned_remaining_values() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    #[derive(ergonomics::EnumCode)]
    #[code(catalog)]
    enum Tracked {
        #[code("first")]
        First,
        #[code("second")]
        Second,
        #[code("third")]
        Third,
    }

    impl Drop for Tracked {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    let mut values = Tracked::ALL.into_iter();
    let first = values.next().unwrap();
    assert_eq!(first.index(), 0);
    assert_eq!(values.len(), 2);
    assert_eq!(DROPS.load(Ordering::SeqCst), 0);
    drop(values);
    assert_eq!(DROPS.load(Ordering::SeqCst), 2);
    assert_eq!(first.as_str(), "first");
    drop(first);
    assert_eq!(DROPS.load(Ordering::SeqCst), 3);
}
