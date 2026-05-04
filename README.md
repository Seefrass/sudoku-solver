# Prerequesites

## (1) rustup (toolchain for rust)
make sure [rustup](https://rustup.rs/) is installed on your system.

rustup can be installed by running:
```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
or by following the [tutorial](https://rust-lang.org/tools/install/) on their page.

after installing double-check if you are using the latest version of rustc (currently 1.95.0) by running

```
rustup show
rustc --version
```

## (2) minisat
make sure minisat is installed on your system.

minisat can be installed by running:
```
sudo apt-get install minisat
```

or by compiling the [binary](https://github.com/niklasso/minisat.git) yourself following
this [tutorial](https://mintlify.wiki/niklasso/minisat/installation) if needed.

after installing double-check if it works by running

```
minisat
```

# Building

build the project by running the following code in the root directory:

```
cargo build --release
```

your binary should now be located in `target/release/sudoku_solver` although it is recommended to run the project by using `cargo run` in the root directory

# Running

run the program using:

```
cargo run
```

The program now reads sudokus from stdin.
For any input that is not a sudoku in the required format the program may panic or produce some other output.
In this optimized version of the program some features like proper input parsing are omitted in order to gain performance.
The program terminates whenever an empty line is read from stdin.

## Extra features

In order to make use of additional features, like proper input sanitization and benchmarks or to see some debug information from `minisat` you can
run the program with additional arguments:

```
cargo run --release --features extra
```

## Tests

If you want to run the tests for the solve() method run:

```
cargo test
```
