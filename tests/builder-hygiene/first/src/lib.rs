#![deny(warnings)]
#![forbid(unsafe_code)]

pub trait Shape {
    type Out: ?Sized;
}

#[macro_export]
macro_rules! with_first {
    ($next:path, $finish:path) => {
        $next!($finish; <T as $crate::Shape>::Out);
    };
}
