use malachite::Integer;
use malachite::base::num::arithmetic::traits::Pow;

pub fn solve_array() -> i64 {
    let a = Integer::from(1);
    let b = Integer::from(1);
    let mut fibos = vec![a, b];

    loop {
        let length = fibos.len();
        let c = &fibos[length - 1] + &fibos[length - 2];
        if c.to_string().len() >= 1000 {
            break;
        }

        fibos.push(c);
    }

    (fibos.len() + 1) as i64
}

pub fn solve_swap() -> i64 {
    let mut a = Integer::from(1);
    let mut b = Integer::from(1);
    let mut count = 2;
    while b.to_string().len() < 1000 {
        let c = a + &b;
        a = b;
        b = c;
        count += 1;
    }

    count
}

pub fn solve_compare() -> i64 {
    let mut a = Integer::from(1);
    let mut b = Integer::from(1);
    let mut count = 2;
    let limit = Integer::from(10).pow(999);

    while &b < &limit {
        let c = a + &b;
        a = b;
        b = c;
        count += 1;
    }

    count
}
