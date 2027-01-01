use ergonomics_reference::route_table::RouteTable;
fn main() {
    let mut table = RouteTable::builder()
        .namespace("services")
        .routes([("api", 8080)])
        .allow(|_| true)
        .build()
        .unwrap();
    table.routes.clear();
}
