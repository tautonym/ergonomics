<p align="center">
  <img src="https://raw.githubusercontent.com/tautonym/ergonomics/main/docs/assets/ergonomics-banner.png" alt="Ergonomics">
</p>

Rust macros for builders, validation, field access, delegation, and standard traits.
Pick the macros you need. Generated code uses `core` and works in `no_std` crates.

```toml
[dependencies]
ergonomics = "0.32"
```

```rust
use ergonomics::{Builder, With};

#[derive(Builder, With)]
struct Request {
    #[builder(into)]
    path: String,
    #[builder(default = 3)]
    #[with]
    attempts: u8,
}

let request = Request::builder().path("/health").build();
assert_eq!(request.attempts, 3);

let once = request.with_attempts(1);
assert_eq!(once.path, "/health");
assert_eq!(once.attempts, 1);
```

The compiler checks that you supply `path` exactly once. The default runs
only if you omit `attempts`. The `#[with]` field gets a consuming update method.

## From a checkout

```sh
cargo run -p ergonomics --example create_schedule
cargo doc -p ergonomics --no-deps --open
cargo test --workspace --locked
python3 tests/check.py
```

The last command runs the examples, consumer builds, and diagnostic tests.
It requires Python 3 and Clippy.

Rust 1.88 or later. Licensed under MIT or Apache-2.0.
