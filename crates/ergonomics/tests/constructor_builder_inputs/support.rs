use std::cell::Cell;
use std::rc::Rc;

pub(super) struct Converted {
    pub conversions: Rc<Cell<usize>>,
    pub value: String,
}

impl From<Converted> for String {
    fn from(value: Converted) -> Self {
        value.conversions.set(value.conversions.get() + 1);
        value.value
    }
}

pub(super) struct Tracked {
    pub reads: Rc<Cell<usize>>,
    pub drops: Rc<Cell<usize>>,
}

impl AsRef<str> for Tracked {
    fn as_ref(&self) -> &str {
        self.reads.set(self.reads.get() + 1);
        "tracked"
    }
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}
