# The Most Overengineered Calculator

A ridiculously overengineered, memory-safe, compiler-inspired CLI calculator written in Rust.

## Run the current CLI

Evaluate a quoted expression with the enterprise engine by default. Both engines support
ASCII decimal literals, unary minus, parentheses, and whitespace. Diagnostics
for expression inputs identify half-open byte ranges in the original UTF-8 string.
The entire expression is validated before arithmetic starts. During evaluation,
the left operand is evaluated before the right operand.

```sh
cargo run --locked --bin overcalc -- "2 + 3 * (4 - 1)"  # 11
cargo run --locked --bin overcalc -- "1 + 1" --engine naive  # 2
cargo run --locked --bin overcalc -- "1 + 1" --engine enterprise  # 2
```

The parser and semantic analyzer guard recursion at a depth of 128, counting the
root at depth zero. This also bounds left-associated trees during validation.

Alternatively, pass two signed 64-bit operands and an operator as three arguments. Quote
`*` to keep the shell from expanding it.

```sh
cargo run --locked --bin overcalc -- 1 + 1    # 2
cargo run --locked --bin overcalc -- -7 / 3   # -2
cargo run --locked --bin overcalc -- 6 '*' 7  # 42
```

Success writes one result line to stdout and exits with status 0. Invalid
arguments, division by zero, and overflow write one diagnostic to stderr
and exit with status 1.

## Planned CLI

```sh
overcalc benchmark
```

The arithmetic contract uses checked signed 64-bit integers, parentheses, unary minus, and the four basic operators. Division truncates toward zero. Division by zero and overflow produce errors.

## Roadmap

Each milestone gets its own pull request.

- [x] **1. Arithmetic contract and CLI.** Set up the Cargo workspace and CI. Specify integer boundaries, error output, and exit codes so every engine has the same observable behavior.
- [x] **2. Compiler frontend.** Build a zero-copy lexer, Pratt parser, arena-backed AST, semantic analysis, and a direct evaluator. Borrowed input and byte spans let diagnostics point to the original expression while node IDs expose the arena's storage model.
- [x] **3. IR, bytecode, and VM.** Lower the AST to linear IR, emit register bytecode, and execute it in the enterprise engine. Separate representations make it possible to measure compilation and repeatedly execute a compiled program.
- [x] **4. Optimization passes.** Implement constant folding and compare instruction counts. Failed folds stay at their original execution positions so the first reported arithmetic error survives optimization.
- [x] **5. Memory and allocation tracking.** Reuse preallocated VM registers and count heap allocations. Target zero allocations during repeated execution of an already compiled program with initialized buffers.
- [ ] **6. Verification.** Add property tests, fuzzing, Miri, and CLI integration tests. Compare both engines and use explicit expected results to check the shared frontend.
- [ ] **7. Benchmarks and published results.** Add Criterion benchmarks, the benchmark command, and architecture and measurement docs. Measure end-to-end evaluation, compilation, and VM execution with and without optimization. Record the environment and report measured results.

## Pull request reviews

After implementation, review each PR in a separate verification pass against its acceptance criteria and diff. Record:

1. Verification commands, observed results, and remaining gaps.
2. The intentionally added bottleneck or implementation complexity and why it is worth studying. Mark predicted costs as hypotheses until measured.
3. A technically defensible way to make the design harder, including the behavior or invariant it would let us test.
4. Whether that design belongs in the current PR or a later milestone, and which correctness issues were fixed.

## Execution pipeline

Both engines share the lexer, Pratt parser, arena AST, and semantic analysis.
Parsed and checked node IDs have distinct Rust types. The naive engine walks
the checked tree directly. The enterprise engine lowers that same tree to
linear IR, verifies and optimizes it, emits in-memory register instructions, and
executes them in order.
Bytecode uses Rust enum instructions with a separate source span table.

Each IR definition produces one virtual value. The emitter assigns it a
register. The VM currently allocates one register slot per definition for
each convenience run with `Program::execute`. A compiled `Program` can execute repeatedly without re-parsing or
re-emitting bytecode. The compiler preserves left-to-right evaluation order
and original source locations when converting arithmetic operations.

The constant folding pass replaces successful arithmetic on known constants
and removes unused constants. It retains potentially failing operations in
order, with their original source spans. The IR verifier checks operand
definitions and the result ID before optimization and again before emission.
For `-(2 + 3 * (4 - 1))`, the instruction count falls from eight to one.

## Reusable execution memory

```rust
use calc_core::compile_expression;

let program = compile_expression("2 + 3 * 4")?;
let mut execution = program.prepare();
assert_eq!(execution.execute()?, 14);
assert_eq!(execution.execute()?, 14);
# Ok::<(), calc_core::ExpressionError>(())
```

Preparation allocates one register buffer bound to the borrowed program.
Execution requires exclusive access to that buffer. Verified instructions write
operands before reading them, so repeated runs and retries after arithmetic
errors reuse the buffer without clearing it. Independent executions can borrow
the same program with separate buffers.

Run the standalone allocation experiment with:

```sh
cargo run --locked --release -p calc-core --example allocations
```

It counts allocator calls, including reallocation and zeroed allocation, in a
single-threaded process. Compilation, preparation, expected results, and output
formatting occur outside the measured loops. It checks results during each run.
On 2026-12-03, local release execution on Darwin arm64 with rustc 1.100.1
reported 1,000 fresh-buffer allocations and zero reused-buffer allocations
for each of three 1,000-run cases: a successful folded expression, division
by zero, and negation overflow. This measures allocator calls for those inputs.
The successful expression is constant-folded to one instruction. Memory
footprint, compilation allocations, and timing comparisons remain future work.
The allocator wrapper uses documented unsafe forwarding to System in the
example executable. The library continues to forbid unsafe code.
