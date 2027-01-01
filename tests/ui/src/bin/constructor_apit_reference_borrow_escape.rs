use ergonomics_reference::route_table::RouteTable;
fn main() {
    let table = {
        let name = String::from("api");
        RouteTable::builder()
            .namespace("services")
            .routes([(name.as_str(), 8080)])
            .allow(|_| true)
            .build()
            .unwrap()
    };
    println!("{:?}", table.port("api"));
}
