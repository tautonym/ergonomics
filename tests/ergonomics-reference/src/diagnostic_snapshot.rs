//! Diagnostic views of a live cache without formatting its payloads or refresh state.

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Snapshot<T> {
    #[debug(show)]
    revision: u64,
    #[debug(summary = Cache::summary)]
    cache: Cache<T>,
    #[debug(redact)]
    endpoint: String,
    #[debug(skip)]
    refresh: RefreshState,
}

struct Cache<T> {
    name: String,
    entries: Vec<T>,
}

struct RefreshState {
    requests: usize,
}

#[derive(Debug)]
pub struct CacheSummary<'a> {
    pub name: &'a str,
    pub entries: usize,
}

impl<T> Cache<T> {
    fn summary(&self) -> CacheSummary<'_> {
        CacheSummary {
            name: &self.name,
            entries: self.entries.len(),
        }
    }
}

impl<T> Snapshot<T> {
    pub fn new(name: impl Into<String>, entries: Vec<T>, endpoint: impl Into<String>) -> Self {
        Self {
            revision: 0,
            cache: Cache {
                name: name.into(),
                entries,
            },
            endpoint: endpoint.into(),
            refresh: RefreshState { requests: 0 },
        }
    }

    pub fn insert(&mut self, entry: T) {
        self.cache.entries.push(entry);
        self.revision += 1;
    }

    pub fn request_refresh(&mut self) {
        self.refresh.requests += 1;
    }

    pub fn refresh_requests(&self) -> usize {
        self.refresh.requests
    }

    pub fn summary(&self) -> CacheSummary<'_> {
        self.cache.summary()
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn into_entries(self) -> Vec<T> {
        self.cache.entries
    }
}
