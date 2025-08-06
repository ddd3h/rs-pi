use rug::{Float, ops::Pow};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let n: usize = if args.len() > 1 {
        args[1].parse().unwrap_or(100)
    } else {
        100
    };

    let prec = ((n as f64) * 3.32192809489).ceil() as u32 + 32;

    let pi = calc_pi_chudnovsky(prec, n);

    println!("{}", pi);
}

fn calc_pi_chudnovsky(prec: u32, n: usize) -> String {
    let mut sum = Float::with_val(prec, 0);

    let terms = (n as f64 / 14.181647462).ceil() as u32 + 5;

    for k in 0..terms {
        // (-1)^k
        let sign = if k % 2 == 0 { 1.0 } else { -1.0 };

        // (6k)!
        let six_k_fact = factorial(6 * k, prec);

        // (3k)!
        let three_k_fact = factorial(3 * k, prec);

        // (k!)^3
        let k_fact = factorial(k, prec);
        let mut k_fact_cubed = Float::with_val(prec, &k_fact * &k_fact); // k_fact^2
        k_fact_cubed *= &k_fact; // k_fact^3

        // (545140134k + 13591409)
        let m = Float::with_val(prec, 545140134u64 * k as u64 + 13591409u64);

        // 640320^(3k)
        let base = Float::with_val(prec, 640320u64);
        let base_pow = base.pow(3 * k);

        // 項
        let mut term = Float::with_val(prec, sign);
        term *= six_k_fact;
        term *= m;
        term /= &three_k_fact;
        term /= &k_fact_cubed;
        term /= &base_pow;

        sum += term;
    }

    // π = (426880 * sqrt(10005)) / sum
    let c = Float::with_val(prec, 426880);
    let sqrt10005 = Float::with_val(prec, 10005).sqrt();

    let pi = &c * sqrt10005 / sum;

    pi.to_string_radix(10, Some(n))
}

// 多倍長階乗
fn factorial(n: u32, prec: u32) -> Float {
    let mut f = Float::with_val(prec, 1);
    for i in 1..=n {
        f *= i;
    }
    f
}
