use utils::FileReader;

fn parse<T>(mut iter: T) -> (String, u64, u64)
where
    T: Iterator<Item = String>,
{
    let seed = iter
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .nth(1)
        .unwrap()
        .to_string();
    let start = iter
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = iter
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();
    (seed, start as u64, length as u64)
}

// 1-indexed
fn get_char_at_idx(seed: &str, idx: u64) -> char {
    if idx < ((seed.len() + 1) as u64) {
        return seed.chars().nth(idx as usize - 1).unwrap();
    }
    let mut step = 1u64;
    let mut len = seed.len() as u64;
    loop {
        let next_len = len + step;
        if next_len >= idx {
            break;
        }
        len = next_len;
        step += 1;
    }
    let idx_in_step = idx - len;
    get_char_at_idx(seed, step + (step - idx_in_step))
}

fn main() {
    let file_name = std::env::args().nth(1).expect("Usage: <binary> input.txt");
    let (seed, start, length) = parse(FileReader::new(file_name.as_str()));
    println!(
        "Part 1: Password is {}",
        (start..start + length)
            .map(|idx| get_char_at_idx(seed.as_str(), idx as u64))
            .collect::<String>()
    );
    println!(
        "Part 2: Secure password is {}",
        (start + 100000000000000..start + length + 100000000000000)
            .map(|idx| get_char_at_idx(seed.as_str(), idx as u64))
            .collect::<String>()
    );
}
