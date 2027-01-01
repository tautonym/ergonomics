//! Allocation-free generic trait capabilities and default policies.

#[derive(ergonomics::Clone, ergonomics::Copy)]
pub struct SharedPacket<'a, T: ?Sized, const N: usize> {
    pub context: &'a T,
    pub bytes: &'a [u8; N],
    pub tag: core::marker::PhantomData<T>,
}

pub fn copy_shared_packet<'a, T: ?Sized, const N: usize>(
    packet: SharedPacket<'a, T, N>,
) -> (SharedPacket<'a, T, N>, SharedPacket<'a, T, N>) {
    (packet, packet)
}

pub fn clone_shared_packet<'a, T: ?Sized, const N: usize>(
    packet: &SharedPacket<'a, T, N>,
) -> SharedPacket<'a, T, N> {
    core::clone::Clone::clone(packet)
}

#[derive(ergonomics::Clone, ergonomics::Copy)]
#[clone(bound())]
#[copy(bound())]
pub struct Factory<T> {
    pub make: fn() -> T,
}

pub fn copy_factory<T>(factory: Factory<T>) -> (Factory<T>, Factory<T>) {
    (factory, factory)
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
#[partial_eq(bound())]
#[eq(bound())]
#[hash(bound())]
pub struct TypedKey<Tag, const N: usize> {
    pub sequence: u64,
    pub bytes: [u8; N],
    pub tag: core::marker::PhantomData<Tag>,
}

pub fn equal_keys<Tag, const N: usize>(left: &TypedKey<Tag, N>, right: &TypedKey<Tag, N>) -> bool {
    left == right
}

pub fn hash_key<Tag, const N: usize, H: core::hash::Hasher>(key: &TypedKey<Tag, N>, state: &mut H) {
    core::hash::Hash::hash(key, state);
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[partial_ord(bound())]
#[ord(bound())]
pub struct OrderedKey<Tag, const N: usize> {
    pub sequence: u64,
    pub bytes: [u8; N],
    pub marker: core::marker::PhantomData<Tag>,
}

pub fn compare_ordered_keys<Tag, const N: usize>(
    left: &OrderedKey<Tag, N>,
    right: &OrderedKey<Tag, N>,
) -> core::cmp::Ordering {
    core::cmp::Ord::cmp(left, right)
}

pub fn partially_compare_ordered_keys<Tag, const N: usize>(
    left: &OrderedKey<Tag, N>,
    right: &OrderedKey<Tag, N>,
) -> Option<core::cmp::Ordering> {
    core::cmp::PartialOrd::partial_cmp(left, right)
}

#[derive(ergonomics::Default)]
pub struct DefaultPacketOptions<'a, Tag, const N: usize> {
    #[default([0; N])]
    pub bytes: [u8; N],
    #[default("audit")]
    pub label: &'a str,
    pub marker: core::marker::PhantomData<Tag>,
}

pub fn default_packet_options<'a, Tag, const N: usize>() -> DefaultPacketOptions<'a, Tag, N> {
    core::default::Default::default()
}

#[derive(ergonomics::Default)]
pub enum DefaultRetryPolicy<T> {
    Supplied(T),
    #[default]
    Backoff {
        #[default(3)]
        attempts: u8,
        #[default(100)]
        delay_ms: u16,
    },
}

pub fn default_retry_policy<T>() -> DefaultRetryPolicy<T> {
    core::default::Default::default()
}
