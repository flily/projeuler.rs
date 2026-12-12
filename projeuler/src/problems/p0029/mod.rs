use crate::framework::Problem;

mod naive;
mod naive_sort;

pub static INFO: std::sync::LazyLock<Problem> = std::sync::LazyLock::new(||
    Problem::init(29, "Distinct Powers")
        .with_answer(9183)
        .solution("naive (hash set)", naive::solve)
        .solution("naive (sorted array)", naive_sort::solve)
        .solution("naive (sorted array, prealloc)", naive_sort::solve_prealloc)
);
