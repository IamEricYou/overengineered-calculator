use calc_core::{compile_expression, compile_unoptimized, evaluate_expression};
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn pipeline(criterion: &mut Criterion) {
    let source = "2 + 3 * (4 - 1)";
    criterion.bench_function("naive end to end", |b| {
        b.iter(|| evaluate_expression(black_box(source)).unwrap());
    });
    criterion.bench_function("enterprise end to end", |b| {
        b.iter(|| {
            compile_expression(black_box(source))
                .unwrap()
                .execute()
                .unwrap()
        });
    });

    for (mode, compile) in [
        ("unoptimized", compile_unoptimized as fn(&str) -> _),
        ("optimized", compile_expression),
    ] {
        criterion.bench_function(&format!("compile {mode}"), |b| {
            b.iter_with_large_drop(|| compile(black_box(source)).unwrap());
        });
        let program = compile(source).unwrap();
        let mut execution = program.prepare();
        criterion.bench_function(&format!("prepared VM {mode}"), |b| {
            b.iter(|| execution.execute().unwrap());
        });
    }
}

criterion_group!(benches, pipeline);
criterion_main!(benches);
