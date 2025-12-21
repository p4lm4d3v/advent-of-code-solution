extern crate d2;

fn main() {
    let input = include_str!("./input2.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> i64 {
    let raw_ranges: Vec<&str> = input.split(",").collect::<Vec<_>>();
    let ranges: Vec<_> = raw_ranges.iter().map(|raw| {
        let mut split_range = raw.split("-");
        let left = split_range.next().unwrap();
        let right = split_range.next().unwrap();
        let l: i64 = left.parse().expect(&format!("Failed parsing: {}", left));
        let r: i64 = right.parse().expect(&format!("Failed parsing: {}", right));

        l..=r
    }).collect();

    let mut result = 0;
    for range in ranges {
        for e in range {
            if d2::is_invalid_id2(e) {
                println!("Invalid id: {}", e);
                result += e;
            }
        }
    }

    result
}

