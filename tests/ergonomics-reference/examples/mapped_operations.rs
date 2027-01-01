use ergonomics_reference::mapped_operations::{Client, TaskRegistry};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new("https://example.invalid");
    println!("{:?}", client.get("/events")?);
    println!("{:?}", client.post("/jobs")?);

    let mut tasks = TaskRegistry::default();
    tasks.worker("cleanup")?;
    tasks.service("api")?;
    println!("{:?}", tasks.tasks());
    Ok(())
}
