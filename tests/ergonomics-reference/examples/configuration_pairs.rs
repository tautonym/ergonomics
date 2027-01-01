//! Run with `cargo run -p ergonomics-reference --example configuration_pairs`.

use ergonomics_reference::configuration_pairs::{apply_pairs, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = apply_pairs(
        Limits::default(),
        [("MIN", "30"), ("MAX", "40"), ("LABEL", "worker")],
    )?;
    assert_eq!((config.minimum, config.maximum), (30, 40));
    println!("{config:?}");
    Ok(())
}
