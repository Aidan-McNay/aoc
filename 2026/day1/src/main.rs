use std::collections::HashMap;
use utils::FileReader;

fn main() {
    let file_name = std::env::args().nth(1).expect("Usage: <binary> input.txt");
    let mut id_freq = FileReader::new(file_name.as_str())
        .map(|id| id.parse::<usize>().unwrap())
        .fold(HashMap::new(), |mut acc, id| {
            *acc.entry(id).or_insert(0 as usize) += 1;
            acc
        })
        .into_iter()
        .collect::<Vec<_>>();
    id_freq.sort_by_key(|(_, freq)| *freq);
    let top_3_product = id_freq
        .iter()
        .rev()
        .take(3)
        .fold(1, |product, (id, _)| product * *id);
    println!("Part 1: Product of Top 3 is {}", top_3_product);
    let bottom_3_product = id_freq
        .iter()
        .take(3)
        .fold(1, |product, (id, _)| product * *id);
    println!("Part 2: Product of Bottom 3 is {}", bottom_3_product)
}
