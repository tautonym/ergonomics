#![deny(warnings)]
#![forbid(unsafe_code)]

pub trait Shape {
    type Out: ?Sized;
}

#[macro_export]
macro_rules! with_second {
    ($finish:path; $($first:tt)*) => {
        $finish!([$($first)*] [<T as $crate::Shape>::Out]);
    };
}
