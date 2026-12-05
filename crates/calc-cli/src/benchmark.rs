use calc_core::{compile_expression, compile_unoptimized, evaluate_expression};
use std::{hint::black_box, time::Instant};

pub fn run() {
    let source = "2 + 3 * (4 - 1)";
    let optimized = compile_expression(source).unwrap();
    let unoptimized = compile_unoptimized(source).unwrap();
    let mut optimized_run = optimized.prepare();
    let mut unoptimized_run = unoptimized.prepare();

    println!("Release build: {}", !cfg!(debug_assertions));
    println!("Expression: {source}");
    println!(
        "VM instructions: {} unoptimized, {} optimized",
        unoptimized.instruction_count(),
        optimized.instruction_count()
    );
    measure("naive end to end", || {
        evaluate_expression(black_box(source))
    });
    measure("enterprise end to end", || {
        compile_expression(black_box(source)).and_then(|p| p.execute())
    });
    measure("compile unoptimized", || {
        compile_unoptimized(black_box(source))
    });
    measure("compile optimized", || {
        compile_expression(black_box(source))
    });
    measure("prepared VM unoptimized", || unoptimized_run.execute());
    measure("prepared VM optimized", || optimized_run.execute());
}

fn measure<T>(label: &str, mut operation: impl FnMut() -> T) {
    const RUNS: u32 = 10_000;
    let start = Instant::now();
    for _ in 0..RUNS {
        black_box(operation());
    }
    println!("{label}: {:?}/run ({RUNS} runs)", start.elapsed() / RUNS);
}
