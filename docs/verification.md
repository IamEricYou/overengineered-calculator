# Verification and measurements

```sh
cargo test --locked --workspace
cargo run --locked --release -p calc-core --example allocations
cargo run --locked --release --bin overcalc -- benchmark
cargo bench --locked -p calc-core --bench pipeline
```

The test suite generates 512 expression trees from a fixed seed and evaluates
them independently using i128 arithmetic with i64 range checks after each
operation. Both compiler modes must agree with the direct evaluator, including
structured errors. CLI tests cover observable output and exit status.

CI runs Miri on the core unit tests and reusable execution integration test.
The fuzz job uses libFuzzer to compare the direct evaluator with optimized
and unoptimized VM execution for UTF-8 inputs. Run those jobs locally with
nightly Rust, Miri, and cargo-fuzz installed.

```sh
cargo +nightly miri test --locked -p calc-core --lib
cargo +nightly miri test --locked -p calc-core --test repeated_execution
cargo +nightly fetch --locked --manifest-path fuzz/Cargo.toml
mkdir -p fuzz/corpus/expression
cargo +nightly fuzz run expression fuzz/corpus/expression fuzz/seeds -- -runs=10000 -max_len=1024
```

The benchmark input is `2 + 3 * (4 - 1)`. The unoptimized program has seven
instructions and the optimized program has one. The CLI reports a brief
wall-clock average. Criterion samples end-to-end evaluation, compilation,
and prepared VM execution separately. Its compilation timing defers dropping
the returned program until after the timed batch. Prepared VM timing excludes
compilation and register allocation. Optimized execution here measures loading
the folded result.

## Local sample

Criterion 0.5.1 with `--quick`, Darwin arm64, rustc 1.100.1, release benchmark
profile, 2026-12-06. Values are the center estimates from one illustrative run.

| Operation | Time per iteration |
| --- | ---: |
| Naive end to end | 199.12 ns |
| Enterprise end to end | 409.29 ns |
| Compile unoptimized | 272.61 ns |
| Compile optimized | 336.56 ns |
| Prepared VM unoptimized | 8.9581 ns |
| Prepared VM optimized | 1.9439 ns |

These numbers cover one small input. The optimized and unoptimized prepared
runs execute different instruction streams, and the timing excludes preparation.
