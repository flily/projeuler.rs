use crate::framework::Problem;

mod nums;

mod tpnumbigint;
mod tpmalachite;
mod stringint;
mod stringint_noalloc;

pub static INFO: std::sync::LazyLock<Problem> = std::sync::LazyLock::new(||
    Problem::init(13, "Large Sum")
        .with_answer(5537376230)
        .solution("BigInt (num-bigint)", tpnumbigint::solve)
        .solution("BigInt (malachite)", tpmalachite::solve)
        .solution("BigInt by Vec<u8>", stringint::solve)
        .solution("BigInt by Vec<u8> (no alloc)", stringint_noalloc::solve)
);
