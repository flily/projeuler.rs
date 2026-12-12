use crate::framework::Problem;

mod tpnumbitint;
mod tpmalachite;

pub static INFO: std::sync::LazyLock<Problem> = std::sync::LazyLock::new(||
    Problem::init(25, "1000-digit Fibonacci number")
        .with_answer(4782)
        .solution("array BigInt (num-bigint)", tpnumbitint::solve_array)
        .solution("swap string.len() BigInt (num-bigint)", tpnumbitint::solve_swap)
        .solution("swap compare BigInt (num-bigint)", tpnumbitint::solve_compare)
        .solution("array BigInt (malachite)", tpmalachite::solve_array)
        .solution("swap string.len() BigInt (malachite)", tpmalachite::solve_swap)
        .solution("swap compare BigInt (malachite)", tpmalachite::solve_compare)
);
