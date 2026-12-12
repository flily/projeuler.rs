const SIZE: usize = 100;

fn to_vec_int(s: &str, target: &mut [u8]) {
    let l = s.len();
    for (i, c) in s.chars().enumerate() {
        target[l - i - 1] = c as u8 - b'0';
    }
}

fn int_add(a: &mut [u8], b: &[u8]) {
    let mut carry = 0;
    for i in 0..a.len().min(b.len()) {
        let s = a[i] + b[i] + carry;
        a[i] = s % 10;
        carry = s / 10;
    }
}

pub fn solve() -> i64 {
    let mut sum = vec![0u8; SIZE];
    let mut num = vec![0u8; SIZE];

    for n in super::nums::NUMS {
        to_vec_int(n, &mut num);
        int_add(&mut sum, &num);
    }

    let mut result = 0;
    let (mut c, mut found) = (10, false);

    for i in (0..sum.len()).rev() {
        if !found {
            if sum[i] == 0 {
                continue;
            } else {
                found = true;
            }
        }

        result = result * 10 + (sum[i] as i64);
        c -= 1;
        if c <= 0 {
            break;
        }
    }

    result
}