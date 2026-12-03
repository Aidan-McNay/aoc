use utils::FileReader;

fn count_squares(tree_locs: &Vec<Vec<usize>>) -> usize {
    tree_locs
        .iter()
        .enumerate()
        .map(|(row_idx, row)| {
            row.iter()
                .enumerate()
                .flat_map(|(col_idx, first)| {
                    row[col_idx + 1..].iter().map(move |second| (first, second))
                })
                .filter(|(upper_left, upper_right)| {
                    if let Some(second_row) = tree_locs.get(row_idx + *upper_right - *upper_left) {
                        // Check if both other corners exist
                        second_row.binary_search(&upper_left).is_ok()
                            && second_row.binary_search(&upper_right).is_ok()
                    } else {
                        false
                    }
                })
                .count()
        })
        .fold(0usize, |acc, cnt| acc + cnt)
}

// Denoting the square coordinates in the main filter as (row, col)
//
//  (y_1, x_1)
//   #
//          #  (y_2, x_2)
//
//
//
//
// (y_1 + (x_2 - x_1), x_1 - (y_2 - y_1))
// #
//        #  (y_2 + (x_2 - x_1), x_2 - (y_2 - y_1))
fn count_rotated_squares(tree_locs: &Vec<Vec<usize>>) -> usize {
    tree_locs
        .iter()
        .enumerate()
        .map(|(row_idx, row)| {
            row.iter()
                .flat_map(|first| {
                    tree_locs[row_idx..].iter().enumerate().flat_map(
                        move |(snd_row_offset, snd_row)| {
                            snd_row
                                .iter()
                                .filter(|second| *second > first)
                                .map(move |second| {
                                    ((row_idx, first), (row_idx + snd_row_offset, second))
                                })
                        },
                    )
                })
                .filter(|((y_1, x_1), (y_2, x_2))| {
                    tree_locs
                        .get(y_1 + *x_2 - *x_1)
                        .map(|row| row.binary_search(&(*x_1 - *y_2 + *y_1)).is_ok())
                        .unwrap_or(false)
                        && tree_locs
                            .get(y_2 + *x_2 - *x_1)
                            .map(|row| row.binary_search(&(*x_2 - *y_2 + *y_1)).is_ok())
                            .unwrap_or(false)
                })
                .count()
        })
        .fold(0usize, |acc, cnt| acc + cnt)
}

fn main() {
    let file_name = std::env::args().nth(1).expect("Usage: <binary> input.txt");
    let tree_locs = FileReader::new(file_name.as_str())
        .map(|chars| {
            chars
                .chars()
                .enumerate()
                .filter_map(move |(col, c)| if c == '#' { Some(col) } else { None })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    println!("Part 1: {} squares exist", count_squares(&tree_locs));
    println!(
        "Part 2: {} rotated squares exist",
        count_rotated_squares(&tree_locs)
    );
}
