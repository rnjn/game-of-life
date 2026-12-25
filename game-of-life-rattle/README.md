## Conway's game of life implementation in Rattle.
This is iteration 1.

[Rattle](https://github.com/anthropics/rattle) is Anthropic's Rust-like language whose compiler proves programs safe.
This version is written in Rattle's Rust dialect (`#![dialect(Rust)]`), so the compiler proves it
memory safe without contracts or handwritten proofs. It follows the procedural JS version:
a `Grid` that can be seeded, ticked, compared and serialised, plus a small xorshift `Random`
since Rattle's standard library has no random number generator.

Layout

* `gol/` - the library crate and its `#[test]` functions
* `app/` - the binary that animates a random 40x40 board

To setup

Rattle only runs on x86-64 Linux with AVX2. Clone Rattle next to this repository and build its compiler
(this takes 4-6 hours and 32 GiB of memory, see Rattle's README):

```sh
git clone https://github.com/anthropics/rattle ../rattle
(cd ../rattle/rattle && ./bootstrap.sh)
```

If Rattle lives elsewhere, change the `path` in `MODULE.bazel` and the path in `.bazelrc`.

To test

```sh
bazel test //gol:gol_test
```

To run

```sh
bazel run //app:game_of_life
```

#### TODO
* Not yet built with the Rattle compiler. The sources compile and the tests pass under plain `rustc`,
  but `thread::sleep` and `SystemTime` in `app/` are the parts most likely to need changes for Rattle's std.
* Move from the Rust dialect to plain Rattle and add contracts, e.g. that `tick` keeps the grid's size.
