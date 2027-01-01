use ergonomics_reference::route_table::RouteTable;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = String::from("api");
    let admin = String::from("admin");
    let table = RouteTable::builder()
        .namespace("services")
        .routes([(api.as_str(), 8080), (admin.as_str(), 9090)])
        .allow(|name| !name.starts_with('_'))
        .build()?;
    assert_eq!(table.port("api"), Some(8080));
    assert_eq!(table.port("missing"), None);
    println!(
        "{} routes validated for {}",
        table.routes().len(),
        table.namespace()
    );
    Ok(())
}
