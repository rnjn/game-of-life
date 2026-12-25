## Conway's game of life implementation in Rust.
This is iteration 1.

It covers the same ground as the Rattle version in `../game-of-life-rattle`, written as idiomatic Rust:

* `rand` seeds the board, so tests pass a seeded `StdRng` and the binary uses `rand::rng()`
* `Display` renders the grid in place of a `serialise` function
* iterators and `matches!` in place of index loops
* `seed` takes any iterator of `(row, col)` pairs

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

Commit `ed0e4c4` has a Rust version that matches the Rattle one line for line.
