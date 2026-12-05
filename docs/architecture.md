# Why the calculator has a compiler

A single expression is enough to study how one compiler stage earns the right
to make assumptions in the next.

| Boundary | What the next stage depends on | Evidence in this repo |
| --- | --- | --- |
| Source → lexer → Pratt parser | Borrowed token text stays valid and byte spans refer to the original UTF-8 input. Binding power makes multiplication bind more tightly than addition. | Grammar tests check precedence and byte positions. Fuzzing supplies arbitrary UTF-8 to the shared frontend. |
| Parsed arena → checked arena | Literal range checks finish before arithmetic. Parsed and checked IDs belong to different arenas because validation can change the layout. | Distinct ID types prevent cross-arena calls. Minimum-integer and error-order tests cover validation. |
| Checked arena → linear IR → verified IR | Definitions precede their uses and the result ID exists. | Tests construct malformed IR and verify rejection before bytecode emission. |
| Verified IR → optimization → verified IR | Compaction keeps operands valid. Folding preserves the first arithmetic error and its source location. | Tests compare structured results with and without optimization. |
| Bytecode → VM with prepared registers | Every operand is written before it is read, including on a retry after an arithmetic error. An execution borrows the program and owns its scratch buffer. | Repeated-execution tests compare against the direct evaluator. The allocation example measures the prepared path. |

The direct evaluator isolates the compiler backend in comparisons, but shares
the lexer, parser, semantic analysis, and checked arithmetic with the VM.
Generated trees therefore also use a separate i128 reference with an i64
range check at each operation. The extra representations add compile work
while allowing the benchmark to measure compilation and execution separately.
