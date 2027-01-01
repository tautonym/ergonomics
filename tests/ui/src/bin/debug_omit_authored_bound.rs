struct NoDebug;
#[derive(ergonomics::Debug)]
#[debug(bound(T: core::fmt::Debug))]
struct Config<T>(#[debug(omit)] T);
fn main() {
    println!("{:?}", Config(NoDebug));
}
