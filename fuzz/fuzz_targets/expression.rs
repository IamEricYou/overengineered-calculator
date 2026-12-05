#![no_main]

use calc_core::{compile_expression, compile_unoptimized, evaluate_expression};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(source) = std::str::from_utf8(bytes) {
        let expected = evaluate_expression(source);
        assert_eq!(
            compile_expression(source).and_then(|p| p.execute()),
            expected
        );
        assert_eq!(
            compile_unoptimized(source).and_then(|p| p.execute()),
            expected
        );
    }
});
