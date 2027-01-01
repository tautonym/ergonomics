//! Authored request and registration policy with selected operation adapters.
//!
//! ```
//! use ergonomics_reference::mapped_operations::{Client, TaskRegistry};
//!
//! let request = Client::new("https://example.invalid").get("/events")?;
//! assert_eq!(request.url, "https://example.invalid/events");
//! let mut tasks = TaskRegistry::default();
//! tasks.worker("cleanup")?;
//! tasks.service("api")?;
//! assert_eq!(tasks.tasks().len(), 2);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    pub url: String,
}

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
#[error("request paths must begin with a slash")]
pub struct InvalidPath;

pub struct Client {
    base: &'static str,
}

#[ergonomics::delegate(to = self)]
impl Client {
    pub fn new(base: &'static str) -> Self {
        Self { base }
    }

    pub fn request(&self, method: Method, path: &str) -> Result<Request, InvalidPath> {
        if !path.starts_with('/') {
            return Err(InvalidPath);
        }
        Ok(Request {
            method,
            url: format!("{}{path}", self.base),
        })
    }

    #[delegate(method = request, args(Method::Get, path))]
    pub fn get(&self, path: &str) -> Result<Request, InvalidPath>;

    #[delegate(method = request, args(Method::Post, path))]
    pub fn post(&self, path: &str) -> Result<Request, InvalidPath>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskKind {
    Worker,
    Service,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Task {
    pub name: String,
    pub kind: TaskKind,
}

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
#[error("task {0} is already registered")]
pub struct DuplicateTask(String);

#[derive(Default)]
pub struct TaskRegistry {
    tasks: Vec<Task>,
}

#[ergonomics::delegate(to = self)]
impl TaskRegistry {
    pub fn register(&mut self, name: String, kind: TaskKind) -> Result<usize, DuplicateTask> {
        if self.tasks.iter().any(|task| task.name == name) {
            return Err(DuplicateTask(name));
        }
        let index = self.tasks.len();
        self.tasks.push(Task { name, kind });
        Ok(index)
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    #[delegate(method = register, args(name.into(), TaskKind::Worker))]
    pub fn worker(&mut self, name: impl Into<String>) -> Result<usize, DuplicateTask>;

    #[delegate(method = register, args(name.into(), TaskKind::Service))]
    pub fn service(&mut self, name: impl Into<String>) -> Result<usize, DuplicateTask>;
}
