use ergonomics_conditional_fixture::config::{Codec, Config, ConfigPatch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::builder().build();
    config.validate()?;
    println!("defaults: {config:?}");

    let updated = ConfigPatch::new().workers(12).try_apply(config)?;
    println!("updated: {updated:?}");
    println!("codecs: {}", Codec::COUNT);
    Ok(())
}
