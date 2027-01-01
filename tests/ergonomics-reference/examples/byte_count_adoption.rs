#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::adoption::byte_count::{adapted, original};

fn original_call_site(
    initial: u64,
    lengths: &[usize],
) -> Result<Option<u64>, original::ByteCountOverflow> {
    let mut total = original::ByteCount::from(initial);
    for length in lengths {
        let count = original::ByteCount::try_from(*length)?;
        let Some(next) = total.checked_add(count) else {
            return Ok(None);
        };
        total = next;
    }
    Ok(Some(total.get()))
}

fn adapted_call_site(
    initial: u64,
    lengths: &[usize],
) -> Result<Option<u64>, adapted::ByteCountOverflow> {
    let mut total = adapted::ByteCount::from(initial);
    for length in lengths {
        let count = adapted::ByteCount::try_from(*length)?;
        let Some(next) = total.checked_add(count) else {
            return Ok(None);
        };
        total = next;
    }
    Ok(Some(total.get()))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let before = original_call_site(64, &[128, 256, 512])?;
    let after = adapted_call_site(64, &[128, 256, 512])?;
    assert_eq!(before, Some(960));
    assert_eq!(before, after);

    let before_overflow = original_call_site(u64::MAX, &[1])?;
    let after_overflow = adapted_call_site(u64::MAX, &[1])?;
    assert_eq!(before_overflow, None);
    assert_eq!(before_overflow, after_overflow);

    println!("Checked byte total: {after:?}");
    println!("Overflow remains explicit: {}", after_overflow.is_none());
    println!("Conversion error: {}", adapted::ByteCountOverflow);
    Ok(())
}
