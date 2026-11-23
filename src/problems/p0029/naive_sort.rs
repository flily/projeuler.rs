use num_bigint::BigInt;

pub fn solve() -> i64 {
    let mut set = Vec::new();

    for a in 2..=100 {
        for b in 2..=100 {
            let aa = BigInt::from(a);
            let n = aa.pow(b as u32);

            if let Err(_) = set.binary_search(&n) {
                set.push(n);
                set.sort();
            }
        }
    }

    set.len() as i64
}

pub fn solve_prealloc() -> i64 {
    let mut set = Vec::with_capacity(100 * 100);

    for a in 2..=100 {
        for b in 2..=100 {
            let aa = BigInt::from(a);
            let n = aa.pow(b as u32);

            if let Err(_) = set.binary_search(&n) {
                set.push(n);
                set.sort();
            }
        }
    }

    set.len() as i64
}