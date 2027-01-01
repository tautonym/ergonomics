use ergonomics_reference::checked_config::PgConfig;
fn main() {
    let _ = PgConfig::default().with_session("not a session");
}
