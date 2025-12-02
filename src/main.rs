use std::fs;

#[derive(Debug)]
struct Range {
    lower: i64,
    upper: i64,
}

fn count_digits(n: i64) -> i64 {
    // count the number of decimal digits in n
    let mut length = 0;
    let mut current = n;
    while current > 0 {
        length += 1;
        current = current / 10;
    }
    return length;
}

fn check_repeated(n: i64) -> bool {
    // test if n is of the form ABCABC
    let length = count_digits(n);
    if length % 2 == 1 {
        return false;
    }
    let half_length = length / 2;
    let first_half = n / i64::pow(10, half_length.try_into().unwrap());
    let second_half = n - i64::pow(10, half_length.try_into().unwrap()) * first_half;
    if first_half == second_half {
        println!("n {} f {} s {}", n, first_half, second_half)
    }
    return first_half == second_half;
}

fn all_equal(vec: Vec<i64>) -> bool {
    if vec.len() == 0 {
        return true;
    }
    let first = vec[0];
    for item in vec.iter() {
        if *item != first {
            return false;
        }
    }
    // println!("all equal {:?}", vec);
    return true;
}

fn check_k_repeats(n: i64, k: i64) -> bool {
    let length = count_digits(n);
    if length % k != 0 {
        // a repeating id must have k groups of (n/k) digits
        return false;
    }
    let mut main = n;
    let mut parts: Vec<i64> = Vec::new();
    let part_length = length / k;
    let ten_to_pl = i64::pow(10, part_length.try_into().unwrap());
    for _ in 0..k {
        parts.push(main % ten_to_pl);
        main = main / ten_to_pl
    }
    // println!("n {} k {} parts {:?}", n, k, parts);
    return all_equal(parts);
}

fn check_multiple_repeated(n: i64) -> bool {
    // Check for multiple repeated digtis like ABAB or ABABAB
    let length = count_digits(n);
    for k in 2..length + 1 {
        if check_k_repeats(n, k) {
            return true;
        }
    }
    return false;
}

fn read_input() -> Vec<Range> {
    let file_contents = fs::read_to_string("input-2.txt").expect("File should not be empty");
    let mut ranges: Vec<Range> = Vec::new();
    for pair in file_contents.trim().split(",") {
        if pair.trim().len() == 0 {
            continue;
        }
        let chars = pair.split("-").collect::<Vec<&str>>();
        // println!("|{}| {} {}", pair, chars[0], chars[1]);
        // i32 is not big enough for eg. 3395595155
        ranges.push(Range {
            lower: chars[0].parse::<i64>().unwrap(),
            upper: chars[1].parse::<i64>().unwrap(),
        })
    }

    return ranges;
}

fn part_1() {
    let ranges = read_input();
    let mut dup_ids_sum = 0;
    for range in ranges {
        println!("l {} u {}", range.lower, range.upper);
        for n in range.lower..(range.upper + 1) {
            if check_repeated(n) {
                dup_ids_sum += n;
            }
        }
    }
    println!("{}", dup_ids_sum);
}

fn main() {
    let ranges = read_input();
    let mut dup_ids_sum = 0;
    for range in ranges {
        println!("l {} u {}", range.lower, range.upper);
        for n in range.lower..(range.upper + 1) {
            if check_multiple_repeated(n) {
                dup_ids_sum += n;
            }
        }
    }
    println!("{}", dup_ids_sum);
}
