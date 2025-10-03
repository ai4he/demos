use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[derive(Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub operation: String,
    pub radix: String,
    pub native_time_ns: f64,
    pub conversion_time_ns: f64,
    pub total_time_ns: f64,
    pub result_value: String,
    pub analysis: String,
}

/// Binary (base-2) operations - native CPU operations
#[wasm_bindgen]
pub struct BinaryOps;

#[wasm_bindgen]
impl BinaryOps {
    pub fn add(a: f64, b: f64) -> f64 {
        a + b
    }

    pub fn multiply(a: f64, b: f64) -> f64 {
        a * b
    }

    pub fn divide(a: f64, b: f64) -> f64 {
        a / b
    }

    pub fn power(base: f64, exp: f64) -> f64 {
        base.powf(exp)
    }
}

/// Decimal (base-10) operations - requires string conversion
#[wasm_bindgen]
pub struct DecimalOps;

#[wasm_bindgen]
impl DecimalOps {
    pub fn add(a: f64, b: f64) -> f64 {
        // The CPU still does binary arithmetic
        // Decimal representation is just for I/O
        a + b
    }

    pub fn multiply(a: f64, b: f64) -> f64 {
        a * b
    }

    pub fn divide(a: f64, b: f64) -> f64 {
        a / b
    }

    pub fn power(base: f64, exp: f64) -> f64 {
        base.powf(exp)
    }
}

/// Dozenal (base-12) operations - requires string conversion
#[wasm_bindgen]
pub struct DozenalOps;

#[wasm_bindgen]
impl DozenalOps {
    pub fn add(a: f64, b: f64) -> f64 {
        // The CPU still does binary arithmetic
        // Dozenal representation is just for I/O
        a + b
    }

    pub fn multiply(a: f64, b: f64) -> f64 {
        a * b
    }

    pub fn divide(a: f64, b: f64) -> f64 {
        a / b
    }

    pub fn power(base: f64, exp: f64) -> f64 {
        base.powf(exp)
    }
}

/// Complex number operations - different domain, not a radix
#[wasm_bindgen]
pub struct ComplexOps;

#[wasm_bindgen]
impl ComplexOps {
    pub fn add_real(a_re: f64, a_im: f64, b_re: f64, b_im: f64) -> Vec<f64> {
        vec![a_re + b_re, a_im + b_im]
    }

    pub fn multiply_real(a_re: f64, a_im: f64, b_re: f64, b_im: f64) -> Vec<f64> {
        let real = a_re * b_re - a_im * b_im;
        let imag = a_re * b_im + a_im * b_re;
        vec![real, imag]
    }
}

/// Convert a number to dozenal (base-12) string representation
fn to_dozenal(mut num: i64) -> String {
    if num == 0 {
        return "0".to_string();
    }

    let digits = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B'];
    let mut result = String::new();
    let negative = num < 0;

    if negative {
        num = -num;
    }

    while num > 0 {
        let digit = (num % 12) as usize;
        result.insert(0, digits[digit]);
        num /= 12;
    }

    if negative {
        result.insert(0, '-');
    }

    result
}

/// Parse a dozenal string to a number
fn from_dozenal(s: &str) -> Result<i64, String> {
    let mut result: i64 = 0;
    let chars: Vec<char> = s.chars().collect();
    let negative = chars.get(0) == Some(&'-');
    let start = if negative { 1 } else { 0 };

    for ch in &chars[start..] {
        result *= 12;
        let digit = match ch {
            '0'..='9' => *ch as i64 - '0' as i64,
            'A' | 'a' => 10,
            'B' | 'b' => 11,
            _ => return Err(format!("Invalid dozenal digit: {}", ch)),
        };
        result += digit;
    }

    Ok(if negative { -result } else { result })
}

/// Benchmarking router that measures actual performance
#[wasm_bindgen]
pub struct RadixRouter;

#[wasm_bindgen]
impl RadixRouter {
    /// Benchmark addition across different representations
    pub fn benchmark_addition(a: f64, b: f64) -> JsValue {
        let mut results = Vec::new();

        // Binary (native) - no conversion needed
        let start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = BinaryOps::add(a, b);
        let end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();

        results.push(BenchmarkResult {
            operation: "Addition".to_string(),
            radix: "Binary (native)".to_string(),
            native_time_ns: (end - start) * 1_000_000.0,
            conversion_time_ns: 0.0,
            total_time_ns: (end - start) * 1_000_000.0,
            result_value: format!("{}", result),
            analysis: "Native binary arithmetic - no conversion overhead".to_string(),
        });

        // Decimal - with conversion simulation
        let conv_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let a_str = a.to_string();
        let b_str = b.to_string();
        let _a_parsed = a_str.parse::<f64>().unwrap();
        let _b_parsed = b_str.parse::<f64>().unwrap();
        let conv_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let conversion_time = (conv_end - conv_start) * 1_000_000.0;

        let op_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = DecimalOps::add(a, b);
        let op_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let op_time = (op_end - op_start) * 1_000_000.0;

        let result_str = result.to_string();
        let total_time = conversion_time + op_time;

        results.push(BenchmarkResult {
            operation: "Addition".to_string(),
            radix: "Decimal (base-10)".to_string(),
            native_time_ns: op_time,
            conversion_time_ns: conversion_time,
            total_time_ns: total_time,
            result_value: result_str,
            analysis: "Same CPU instructions as binary, but with string conversion overhead".to_string(),
        });

        // Dozenal - with conversion
        let conv_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let a_int = a as i64;
        let b_int = b as i64;
        let a_doz = to_dozenal(a_int);
        let b_doz = to_dozenal(b_int);
        let _a_parsed = from_dozenal(&a_doz).unwrap();
        let _b_parsed = from_dozenal(&b_doz).unwrap();
        let conv_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let conversion_time = (conv_end - conv_start) * 1_000_000.0;

        let op_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = DozenalOps::add(a, b);
        let op_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let op_time = (op_end - op_start) * 1_000_000.0;

        let result_doz = to_dozenal(result as i64);
        let total_time = conversion_time + op_time;

        results.push(BenchmarkResult {
            operation: "Addition".to_string(),
            radix: "Dozenal (base-12)".to_string(),
            native_time_ns: op_time,
            conversion_time_ns: conversion_time,
            total_time_ns: total_time,
            result_value: format!("{} ({}₁₂)", result, result_doz),
            analysis: "Same CPU instructions as binary, conversion overhead is HIGHER than decimal".to_string(),
        });

        serde_wasm_bindgen::to_value(&results).unwrap()
    }

    /// Benchmark multiplication
    pub fn benchmark_multiplication(a: f64, b: f64) -> JsValue {
        let mut results = Vec::new();

        // Binary (native)
        let start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = BinaryOps::multiply(a, b);
        let end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();

        results.push(BenchmarkResult {
            operation: "Multiplication".to_string(),
            radix: "Binary (native)".to_string(),
            native_time_ns: (end - start) * 1_000_000.0,
            conversion_time_ns: 0.0,
            total_time_ns: (end - start) * 1_000_000.0,
            result_value: format!("{}", result),
            analysis: "Native IEEE-754 FMUL instruction".to_string(),
        });

        // Decimal
        let conv_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let a_str = a.to_string();
        let b_str = b.to_string();
        let _a_parsed = a_str.parse::<f64>().unwrap();
        let _b_parsed = b_str.parse::<f64>().unwrap();
        let conv_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let conversion_time = (conv_end - conv_start) * 1_000_000.0;

        let op_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = DecimalOps::multiply(a, b);
        let op_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let op_time = (op_end - op_start) * 1_000_000.0;

        results.push(BenchmarkResult {
            operation: "Multiplication".to_string(),
            radix: "Decimal (base-10)".to_string(),
            native_time_ns: op_time,
            conversion_time_ns: conversion_time,
            total_time_ns: conversion_time + op_time,
            result_value: result.to_string(),
            analysis: "Identical IEEE-754 operation, just with I/O conversion cost".to_string(),
        });

        // Dozenal
        let conv_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let a_int = a as i64;
        let b_int = b as i64;
        let a_doz = to_dozenal(a_int);
        let b_doz = to_dozenal(b_int);
        let _a_parsed = from_dozenal(&a_doz).unwrap();
        let _b_parsed = from_dozenal(&b_doz).unwrap();
        let conv_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let conversion_time = (conv_end - conv_start) * 1_000_000.0;

        let op_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = DozenalOps::multiply(a, b);
        let op_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let op_time = (op_end - op_start) * 1_000_000.0;

        let result_doz = to_dozenal(result as i64);

        results.push(BenchmarkResult {
            operation: "Multiplication".to_string(),
            radix: "Dozenal (base-12)".to_string(),
            native_time_ns: op_time,
            conversion_time_ns: conversion_time,
            total_time_ns: conversion_time + op_time,
            result_value: format!("{} ({}₁₂)", result, result_doz),
            analysis: "No computational advantage, only adds conversion complexity".to_string(),
        });

        serde_wasm_bindgen::to_value(&results).unwrap()
    }

    /// Benchmark division
    pub fn benchmark_division(a: f64, b: f64) -> JsValue {
        let mut results = Vec::new();

        // Binary (native)
        let start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = BinaryOps::divide(a, b);
        let end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();

        results.push(BenchmarkResult {
            operation: "Division".to_string(),
            radix: "Binary (native)".to_string(),
            native_time_ns: (end - start) * 1_000_000.0,
            conversion_time_ns: 0.0,
            total_time_ns: (end - start) * 1_000_000.0,
            result_value: format!("{}", result),
            analysis: "Native IEEE-754 FDIV instruction".to_string(),
        });

        // Decimal
        let conv_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let a_str = a.to_string();
        let b_str = b.to_string();
        let _a_parsed = a_str.parse::<f64>().unwrap();
        let _b_parsed = b_str.parse::<f64>().unwrap();
        let conv_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let conversion_time = (conv_end - conv_start) * 1_000_000.0;

        let op_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = DecimalOps::divide(a, b);
        let op_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let op_time = (op_end - op_start) * 1_000_000.0;

        results.push(BenchmarkResult {
            operation: "Division".to_string(),
            radix: "Decimal (base-10)".to_string(),
            native_time_ns: op_time,
            conversion_time_ns: conversion_time,
            total_time_ns: conversion_time + op_time,
            result_value: result.to_string(),
            analysis: "Base-12 doesn't avoid repeating decimals (1/5 = 0.2497...₁₂)".to_string(),
        });

        // Dozenal
        let conv_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let a_int = a as i64;
        let b_int = b as i64;
        let a_doz = to_dozenal(a_int);
        let b_doz = to_dozenal(b_int);
        let _a_parsed = from_dozenal(&a_doz).unwrap();
        let _b_parsed = from_dozenal(&b_doz).unwrap();
        let conv_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let conversion_time = (conv_end - conv_start) * 1_000_000.0;

        let op_start = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let result = DozenalOps::divide(a, b);
        let op_end = web_sys::window()
            .unwrap()
            .performance()
            .unwrap()
            .now();
        let op_time = (op_end - op_start) * 1_000_000.0;

        results.push(BenchmarkResult {
            operation: "Division".to_string(),
            radix: "Dozenal (base-12)".to_string(),
            native_time_ns: op_time,
            conversion_time_ns: conversion_time,
            total_time_ns: conversion_time + op_time,
            result_value: format!("{}", result),
            analysis: "IEEE-754 precision is the same regardless of display radix".to_string(),
        });

        serde_wasm_bindgen::to_value(&results).unwrap()
    }

    /// Educational analysis of why radix routing doesn't improve performance
    pub fn get_analysis() -> String {
        r#"
# Multi-Radix Performance Analysis

## Key Findings:

1. **All arithmetic operations execute at identical speeds** across binary, decimal, and dozenal representations because:
   - CPUs only understand binary (IEEE-754 format)
   - Decimal and dozenal are I/O representations only
   - The actual computation is always binary

2. **Conversion overhead is pure cost** with no computational benefit:
   - String parsing and formatting adds microseconds per operation
   - This overhead scales with data size
   - No accuracy or speed improvements result from conversion

3. **Base-12 doesn't eliminate repeating decimals**:
   - 1/5 = 0.2 (base-10) but 0.2497... (base-12)
   - 1/7 repeats in ALL integer bases
   - IEEE-754 precision is independent of display radix

4. **Complex numbers are a different mathematical domain**, not a radix:
   - Used for specialized calculations (signals, quantum mechanics)
   - Not a replacement for real number arithmetic
   - Adds computational complexity for 2D number representation

## Conclusion:

"Radix routing" adds complexity without benefit. Modern computing uses:
- **Binary internally** (CPU native)
- **Decimal for I/O** (human convention)
- **Specialized number systems** (complex, quaternions) only when mathematically required

Any claim of performance improvements from base-12 or "radix routing" is demonstrably false.
        "#.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_operations() {
        assert_eq!(BinaryOps::add(5.0, 3.0), 8.0);
        assert_eq!(BinaryOps::multiply(4.0, 7.0), 28.0);
        assert_eq!(BinaryOps::divide(10.0, 2.0), 5.0);
    }

    #[test]
    fn test_dozenal_conversion() {
        assert_eq!(to_dozenal(0), "0");
        assert_eq!(to_dozenal(11), "B");
        assert_eq!(to_dozenal(12), "10");
        assert_eq!(to_dozenal(144), "100");
        assert_eq!(from_dozenal("B").unwrap(), 11);
        assert_eq!(from_dozenal("10").unwrap(), 12);
        assert_eq!(from_dozenal("100").unwrap(), 144);
    }

    #[test]
    fn test_all_operations_equal() {
        let a = 42.0;
        let b = 17.0;

        assert_eq!(BinaryOps::add(a, b), DecimalOps::add(a, b));
        assert_eq!(BinaryOps::add(a, b), DozenalOps::add(a, b));

        assert_eq!(BinaryOps::multiply(a, b), DecimalOps::multiply(a, b));
        assert_eq!(BinaryOps::multiply(a, b), DozenalOps::multiply(a, b));
    }
}
