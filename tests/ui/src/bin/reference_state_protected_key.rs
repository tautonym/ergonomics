use ergonomics_reference::state_machine::Key;

fn main() {
    let mut key: Key = "settings/retry".parse().unwrap();
    key.0 = String::new();
}
