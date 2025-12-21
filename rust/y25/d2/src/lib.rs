
pub fn is_invalid_id1(num: i64) -> bool {
    let n = num.to_string();
    let (left, right)= split2(n);
    left == right
}


pub fn is_invalid_id2(num: i64) -> bool {
    let id = num.to_string();
    let n = id.len();

    for pattern_len in 1..=(n / 2) {
        if n % pattern_len == 0 {
            let pattern = &id[0..pattern_len];
            let repeats = n / pattern_len;

            // Check if the pattern repeats throughout
            if id == pattern.repeat(repeats) {
                return true;
            }
        }
    }

    false
}

pub fn split2(s: String) -> (String, String) {
    let split_idx = s.len() / 2;
    let (a, b) = s.split_at(split_idx);
    (a.to_string(), b.to_string())
}
