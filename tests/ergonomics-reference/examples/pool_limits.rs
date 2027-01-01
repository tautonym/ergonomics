use ergonomics_reference::pool_limits::{LimitsResult, PoolLimits};

fn main() -> LimitsResult<()> {
    let limits = PoolLimits::builder()
        .max_connections(16)
        .min_idle(4)
        .build()?
        .with_max_connections(32)?
        .with_min_idle(24)?;
    println!(
        "pool: minimum idle {}, maximum {}",
        limits.min_idle(),
        limits.max_connections()
    );
    let error = limits.with_max_connections(8).unwrap_err();
    println!("rejected: {error}");
    Ok(())
}
