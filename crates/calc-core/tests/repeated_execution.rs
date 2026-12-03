use calc_core::{compile_expression, evaluate_expression};

#[test]
fn prepared_execution_reuses_registers_after_success_and_failure() {
    for source in ["2 + 3 * 4", "1 / 0", "--9223372036854775808"] {
        let program = compile_expression(source).unwrap();
        let expected = evaluate_expression(source);
        let mut first = program.prepare();
        let mut second = program.prepare();
        for _ in 0..100 {
            assert_eq!(first.execute(), expected);
            assert_eq!(second.execute(), expected);
        }
    }
}
