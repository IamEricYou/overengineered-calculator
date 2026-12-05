use std::process::Command;

#[test]
fn success_writes_only_the_result() {
    let output = Command::new(env!("CARGO_BIN_EXE_overcalc"))
        .args(["-7", "/", "3"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"-2\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn failures_write_only_a_diagnostic() {
    for (args, expected) in [
        (vec!["1", "/", "0"], "division by zero"),
        (vec!["-9223372036854775808", "/", "-1"], "integer overflow"),
        (
            vec!["9223372036854775808", "+", "1"],
            "left operand must be a signed 64-bit integer",
        ),
        (
            vec!["1", "+", "oops"],
            "right operand must be a signed 64-bit integer",
        ),
        (vec!["1", "%", "2"], "operator must be one of +, -, *, /"),
        (
            vec![],
            "usage: overcalc <expression> [--engine <naive|enterprise>] | <left> <operator> <right> | benchmark",
        ),
        (vec!["1 / 0"], "division by zero at bytes 2..3"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_overcalc"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, format!("error: {expected}\n").as_bytes());
    }
}

#[test]
fn evaluates_an_expression_with_both_engines() {
    for args in [
        vec!["2 + 3 * (4 - 1)"],
        vec!["2 + 3 * (4 - 1)", "--engine", "naive"],
        vec!["2 + 3 * (4 - 1)", "--engine", "enterprise"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_overcalc"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(output.stdout, b"11\n");
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn reports_expression_option_errors() {
    let usage =
        "usage: overcalc <expression> [--engine <naive|enterprise>] | <left> <operator> <right> | benchmark";
    for (args, diagnostic) in [
        (
            vec!["1+1", "--bad\nflag\r\x1b", "naive"],
            r"unknown option: --bad\nflag\r\u{1b}",
        ),
        (vec!["1+1", "--engin", "naive"], "unknown option: --engin"),
        (vec!["1+1", "--engine"], "missing value for --engine"),
        (
            vec!["1+1", "--engine", "unknown"],
            "available expression engines: naive, enterprise",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_overcalc"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(
            output.stderr,
            format!("error: {diagnostic}; {usage}\n").as_bytes()
        );
    }
}

#[test]
fn benchmark_command_reports_all_pipeline_measurements() {
    let output = Command::new(env!("CARGO_BIN_EXE_overcalc"))
        .arg("benchmark")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "VM instructions: 7 unoptimized, 1 optimized",
        "naive end to end:",
        "enterprise end to end:",
        "compile unoptimized:",
        "compile optimized:",
        "prepared VM unoptimized:",
        "prepared VM optimized:",
    ] {
        assert!(stdout.contains(expected), "{stdout}");
    }
}
