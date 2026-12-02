use std::cmp::Reverse;
use utils::FileReader;
/// Map waypoints to numbers
/// Char | R | O | Y | G | B | V
/// Num  | 6 | 1 | 2 | 3 | 4 | 5
///
/// (Was initially 0-5, but mapping 'r' to 6 was
/// advantageous for the second part, and didn't affect
/// the modular arithmetic of the first)
fn map_char(c: char) -> i32 {
    match c {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected char: '{}'", c),
    }
}

fn total_distance(waypoints: &Vec<i32>) -> usize {
    let (_, total_dist) = waypoints
        .iter()
        .fold((0, 0usize), |(curr_pos, total_dist), e| {
            // Subtracting before mod(6), then adding, maps 0 to 6
            let dist = ((e - curr_pos - 1).rem_euclid(6) + 1) as usize;
            (*e, total_dist + dist)
        });
    total_dist
}

fn main() {
    let file_name = std::env::args().nth(1).expect("Usage: <binary> input.txt");
    let mut waypoints = FileReader::new(file_name.as_str())
        .flat_map(|path| path.chars().map(map_char).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    println!("Part 1: Total Distance is {}", total_distance(&waypoints));
    waypoints.sort_unstable_by_key(|v| Reverse(*v));
    println!(
        "Part 2: Max Sorted Distance is {}",
        total_distance(&waypoints)
    );
}
