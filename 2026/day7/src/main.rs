use std::collections::{HashMap, HashSet};
use utils::FileReader;

type Id = String;

#[derive(Debug)]
enum Instruction {
    Coordinate(usize, usize),
    Offset(isize, isize, Id),
    Between(Id, Id),
}

fn parse_instruction(s: &str) -> (Id, Instruction) {
    let components = s.split_ascii_whitespace().collect::<Vec<_>>();
    let id = components[0].to_string();
    match components[2] {
        "at" => {
            let coords = components[3]
                .split(",")
                .map(|c| c.parse::<usize>().unwrap())
                .collect::<Vec<_>>();
            (id, Instruction::Coordinate(coords[0], coords[1]))
        }
        "between" => (
            id.clone(),
            Instruction::Between(components[3].to_string(), components[5].to_string()),
        ),
        _ => {
            // Offset
            let coords = components[2]
                .split(",")
                .map(|c| c.parse::<isize>().unwrap())
                .collect::<Vec<_>>();
            (
                id.clone(),
                Instruction::Offset(coords[0], coords[1], components[4].to_string()),
            )
        }
    }
}

fn find_from_instruction(
    id: &str,
    instruction: &Instruction,
    instructions: &HashMap<Id, Vec<Instruction>>,
    found: &mut HashMap<Id, (usize, usize)>,
    tried: &mut HashSet<Id>,
) -> Option<(usize, usize)> {
    let coord = match instruction {
        Instruction::Coordinate(x, y) => (*x, *y),
        Instruction::Offset(x_offset, y_offset, offset_from) => {
            let (orig_x, orig_y) = find(offset_from, instructions, found, tried)?;
            (
                orig_x.wrapping_add_signed(*x_offset),
                orig_y.wrapping_add_signed(*y_offset),
            )
        }
        Instruction::Between(id_1, id_2) => {
            let (x_1, y_1) = find(id_1, instructions, found, tried)?;
            let (x_2, y_2) = find(id_2, instructions, found, tried)?;
            ((x_1 + x_2) / 2, (y_1 + y_2) / 2)
        }
    };
    found.insert(id.to_string(), coord);
    Some(coord)
}

fn find(
    id: &str,
    instructions: &HashMap<Id, Vec<Instruction>>,
    found: &mut HashMap<Id, (usize, usize)>,
    tried: &mut HashSet<Id>,
) -> Option<(usize, usize)> {
    if let Some(coord) = found.get(id) {
        return Some(coord.clone());
    };
    if tried.contains(id) {
        return None;
    }
    tried.insert(id.to_string());
    let Some(id_instructions) = instructions.get(id) else {
        return None;
    };
    for instruction in id_instructions {
        if let Some(coord) = find_from_instruction(id, instruction, instructions, found, tried) {
            return Some(coord);
        }
    }
    None
}

fn main() {
    let file_name = std::env::args().nth(1).expect("Usage: <binary> input.txt");
    let instructions: HashMap<String, Vec<Instruction>> = FileReader::new(file_name.as_str())
        .map(|inst| parse_instruction(inst.as_str()))
        .fold(HashMap::new(), |mut map, (id, instr)| {
            map.entry(id).or_default().push(instr);
            map
        });
    let mut found = HashMap::new();
    let mut tried = HashSet::new();
    println!(
        "Part 1: Shovel located at {:?}",
        find("SHOVEL", &instructions, &mut found, &mut tried).unwrap()
    );
    println!(
        "Part 2: X located at {:?}",
        find("X", &instructions, &mut found, &mut tried)
    );
}
