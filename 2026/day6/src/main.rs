use std::collections::{HashMap, HashSet};
use utils::FileReader;

type Connection = (usize, usize);
type Grid = Vec<Vec<usize>>;

fn parse_connection(line: &str) -> Vec<Connection> {
    let mut components = line.split("-");
    let start_id = components.next().unwrap().parse::<usize>().unwrap();
    let end_ids = components
        .next()
        .unwrap()
        .split(",")
        .map(|n| n.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    end_ids
        .into_iter()
        .flat_map(|end| [(start_id, end), (end, start_id)].into_iter())
        .collect()
}

fn mutual(
    id_1: usize,
    id_2: usize,
    connections: &HashMap<usize, Vec<usize>>,
    placed: &HashSet<usize>,
) -> Option<usize> {
    let id_1_connections = connections.get(&id_1).unwrap();
    let id_2_connections = connections.get(&id_2).unwrap();
    id_1_connections
        .iter()
        .filter(|id| !placed.contains(id) && id_2_connections.contains(id))
        .next()
        .copied()
}

fn build_grid_from_seed(
    mut grid: Grid,
    placed: &mut HashSet<usize>,
    connections: &HashMap<usize, Vec<usize>>,
) -> Grid {
    loop {
        let curr_size = grid.len();
        if curr_size * curr_size == connections.len() {
            break grid;
        }
        // Handle next column
        let mut last_inserted = None;
        for (row, is_last) in grid
            .iter_mut()
            .enumerate()
            .map(|(idx, row)| (row, idx == curr_size - 1))
        {
            let val_to_append = if is_last && let Some(last_val) = last_inserted {
                mutual(last_val, *row.last().unwrap(), &connections, &placed).unwrap()
            } else {
                *connections
                    .get(row.last().unwrap())
                    .unwrap()
                    .iter()
                    .filter(|val| !placed.contains(val))
                    .next()
                    .unwrap()
            };
            row.push(val_to_append);
            placed.insert(val_to_append);
            last_inserted = Some(val_to_append);
        }
        // Handle next row
        last_inserted = None;
        let next_row = grid
            .last()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(idx, val)| {
                let is_last = idx == curr_size;
                let val_to_append = if is_last && let Some(last_val) = last_inserted {
                    mutual(last_val, *val, &connections, &placed).unwrap()
                } else {
                    *connections
                        .get(val)
                        .unwrap()
                        .iter()
                        .filter(|val| !placed.contains(val))
                        .next()
                        .unwrap()
                };
                placed.insert(val_to_append);
                last_inserted = Some(val_to_append);
                val_to_append
            })
            .collect::<Vec<_>>();
        grid.push(next_row);
    }
}

fn build_grid(connections: HashMap<usize, Vec<usize>>) -> Grid {
    let corner = connections
        .iter()
        .find(|(_, connections)| connections.len() == 2)
        .unwrap()
        .0;
    build_grid_from_seed(
        vec![vec![*corner]],
        &mut HashSet::from([*corner]),
        &connections,
    )
}

fn coordinates(grid: &Grid, id: usize, row_offset: usize, col_offset: usize) -> (usize, usize) {
    grid.iter()
        .enumerate()
        .filter_map(|(row_idx, row)| {
            row.iter()
                .enumerate()
                .filter_map(|(col_idx, v)| {
                    if *v == id {
                        Some((row_idx + row_offset, col_idx + col_offset))
                    } else {
                        None
                    }
                })
                .next()
        })
        .next()
        .unwrap()
}

fn rotate(grid: Grid) -> Grid {
    let grid_len = grid.len();
    (0..grid_len)
        .map(|col| (0..grid_len).rev().map(|row| grid[row][col]).collect())
        .collect()
}

fn flip_vert(grid: Grid) -> Grid {
    grid.into_iter().rev().collect()
}

fn orient_1(grid: &Grid) -> (usize, usize) {
    let (curr_row, curr_col) = coordinates(grid, 1, 0, 0);
    (47 - curr_row, 30 - curr_col)
}

fn orient(mut grid: Grid) -> (Grid, usize, usize) {
    let (mut row_offset, mut col_offset) = orient_1(&grid);
    for _ in 0..2 {
        for _ in 0..4 {
            if coordinates(&grid, 2, row_offset, col_offset) == (29, 59)
                && coordinates(&grid, 3, row_offset, col_offset) == (56, 35)
            {
                return (grid, row_offset, col_offset);
            }
            grid = rotate(grid);
            (row_offset, col_offset) = orient_1(&grid);
        }
        grid = flip_vert(grid);
        (row_offset, col_offset) = orient_1(&grid);
    }
    panic!("Impossible");
}

fn main() {
    let file_name = std::env::args().nth(1).expect("Usage: <binary> input.txt");
    let connections = FileReader::new(file_name.as_str())
        .flat_map(|line| parse_connection(line.as_str()))
        .fold(HashMap::new(), |mut map, connection| {
            map.entry(connection.0)
                .or_insert_with(Vec::new)
                .push(connection.1);
            map
        });
    let grid = build_grid(connections);
    println!(
        "Part 1: Middle element is {}",
        grid[grid.len() / 2][grid.len() / 2]
    );
    let (grid, row_offset, col_offset) = orient(grid);
    let (coord_row, coord_col) = coordinates(&grid, 2026, row_offset, col_offset);
    println!("Part 2: 2026 located at {},{}", coord_row, coord_col);
}
