//! Native async forwarding also compiles without std or allocation.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub struct Buffer {
    bytes: [u8; 4],
}

#[ergonomics::method(name = r#gen)]
pub async fn first(buffer: &Buffer) -> &u8 {
    core::future::ready(()).await;
    &buffer.bytes[0]
}

#[ergonomics::method]
pub async fn replace(buffer: &mut Buffer, value: u8) -> u8 {
    core::future::ready(()).await;
    core::mem::replace(&mut buffer.bytes[0], value)
}

#[ergonomics::method]
pub async fn finish(buffer: Buffer) -> [u8; 4] {
    core::future::ready(()).await;
    buffer.bytes
}

#[ergonomics::method]
pub async fn tagged<'a, T: ?Sized, const N: usize>(
    buffer: &Buffer,
    tag: &'a T,
) -> (&'a T, [u8; N]) {
    core::future::ready(()).await;
    (tag, [buffer.bytes[0]; N])
}

pub async fn exercise() -> bool {
    let mut buffer = Buffer { bytes: [7; 4] };
    let same = buffer.r#gen().await == first(&buffer).await;
    let old = buffer.replace(11).await;
    let replaced = replace(&mut buffer, 13).await;
    let (tag, values) = buffer.tagged::<str, 2>("borrowed").await;
    let direct = tagged::<str, 2>(&buffer, "borrowed").await;
    let result = Buffer::finish(buffer).await;
    same && old == 7
        && replaced == 11
        && tag == direct.0
        && values == direct.1
        && result == [13, 7, 7, 7]
        && finish(Buffer { bytes: [9; 4] }).await == [9; 4]
}
