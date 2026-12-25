## Conway's game of life implementation in Rust.
This is iteration 1.

It mirrors the Rattle version in `../game-of-life-rattle` line for line, so the two can be compared:
the same `Grid` API, tests and xorshift `Random`, without Rattle's `#![dialect(Rust)]` attribute
and Bazel setup.

To setup

```sh
cargo build
```

To test

```sh
cargo test
```

To run

```sh
cargo run --release
```

To compare with the Rattle version

```sh
diff src/lib.rs ../game-of-life-rattle/gol/src/lib.rt
```
