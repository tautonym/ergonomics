use ergonomics_reference::mapped_operations::{
    Client, InvalidPath, Method, TaskKind, TaskRegistry,
};

#[test]
fn request_adapters_keep_method_selection_and_authored_validation() {
    let client = Client::new("https://example.invalid");
    let get = client.get("/events").unwrap();
    let post = client.post("/jobs").unwrap();
    assert_eq!(
        (get.method, get.url.as_str()),
        (Method::Get, "https://example.invalid/events")
    );
    assert_eq!(
        (post.method, post.url.as_str()),
        (Method::Post, "https://example.invalid/jobs")
    );
    assert_eq!(client.get("events"), Err(InvalidPath));
    assert_eq!(client.post("jobs"), Err(InvalidPath));
}

#[test]
fn task_adapters_keep_registration_order_and_duplicate_policy() {
    let mut registry = TaskRegistry::default();
    assert_eq!(registry.worker("cleanup"), Ok(0));
    assert_eq!(registry.service(String::from("api")), Ok(1));
    let duplicate = registry.service("cleanup").unwrap_err();
    assert_eq!(duplicate.to_string(), "task cleanup is already registered");
    assert_eq!(registry.tasks().len(), 2);
    assert_eq!(registry.tasks()[0].kind, TaskKind::Worker);
    assert_eq!(registry.tasks()[1].kind, TaskKind::Service);
}
