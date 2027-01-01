use ergonomics_reference::parsed_batch::ParsedBatch;

fn main() -> Result<(), std::num::ParseIntError> {
    let batch = ParsedBatch::<u16>::builder()
        .records(["80", "443", "8080"])
        .parser(str::parse::<u16>)
        .build()?;
    println!("ports: {:?}", batch.values());

    let preview = ParsedBatch::<u16>::builder::<_, std::num::ParseIntError, 3>()
        .records(["80", "443", "not selected"])
        .parser(str::parse::<u16>)
        .take(2)
        .build()?;
    println!("preview: {:?}", preview.values());
    Ok(())
}
