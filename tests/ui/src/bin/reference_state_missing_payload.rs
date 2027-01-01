use ergonomics_reference::state_machine::Put;

fn main() {
    let _ = Put::builder()
        .key("settings/retry".parse().unwrap())
        .build();
}
