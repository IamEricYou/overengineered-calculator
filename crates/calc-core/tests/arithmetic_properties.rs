use calc_core::{compile_expression, compile_unoptimized, evaluate_expression};

#[derive(Clone, Copy, Debug)]
enum Failure {
    Overflow,
    DivisionByZero,
}

fn expression(seed: &mut u64, depth: u8) -> (String, Result<i64, Failure>) {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    let choice = *seed >> 32;
    if depth == 0 || choice.is_multiple_of(7) {
        let values = [i64::MIN, i64::MAX, -7, -1, 0, 1, 2, 9];
        let value = values[(choice as usize) % values.len()];
        return (value.to_string(), Ok(value));
    }

    let (left_source, left) = expression(seed, depth - 1);
    if choice % 5 == 4 {
        let result = left.and_then(|left| narrow(-i128::from(left)));
        return (format!("-({left_source})"), result);
    }

    let (right_source, right) = expression(seed, depth - 1);
    let operator = ["+", "-", "*", "/"][(choice % 5) as usize];
    let result = left.and_then(|left| {
        let left = i128::from(left);
        let right = i128::from(right?);
        narrow(match operator {
            "+" => left + right,
            "-" => left - right,
            "*" => left * right,
            "/" if right == 0 => return Err(Failure::DivisionByZero),
            "/" => left / right,
            _ => unreachable!(),
        })
    });
    (format!("({left_source} {operator} {right_source})"), result)
}

fn narrow(value: i128) -> Result<i64, Failure> {
    i64::try_from(value).map_err(|_| Failure::Overflow)
}

#[test]
fn generated_trees_match_wide_integer_reference() {
    let mut seed = 17;
    for _ in 0..512 {
        let (source, expected) = expression(&mut seed, 5);
        let direct = evaluate_expression(&source);
        match expected {
            Ok(value) => assert_eq!(direct, Ok(value), "{source}"),
            Err(failure) => {
                let prefix = match failure {
                    Failure::Overflow => "integer overflow at bytes ",
                    Failure::DivisionByZero => "division by zero at bytes ",
                };
                assert!(
                    direct.as_ref().unwrap_err().to_string().starts_with(prefix),
                    "{source}: {direct:?}"
                );
            }
        }
        for compile in [compile_expression, compile_unoptimized] {
            let program = compile(&source).unwrap();
            let mut execution = program.prepare();
            assert_eq!(execution.execute(), direct, "{source}");
            assert_eq!(execution.execute(), direct, "{source}");
        }
    }
}
