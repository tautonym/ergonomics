use ergonomics_reference::error_boundary::submit;
use std::error::Error;
use std::io;

fn main() -> Result<(), Box<dyn Error>> {
    let request = submit("events", "32", |_| Ok(()))?;
    println!("{}: limit {}", request.topic(), request.limit());

    let invalid = submit("events", "0", |_| Ok(())).unwrap_err();
    println!("{invalid}; has source: {}", invalid.source().is_some());

    let unavailable = submit("events", "32", |_| {
        Err(io::Error::new(io::ErrorKind::BrokenPipe, "writer closed"))
    })
    .unwrap_err();
    println!("{unavailable}; cause: {}", unavailable.source().unwrap());
    Ok(())
}
