use utils::FileReader;

#[derive(PartialEq, Eq, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Illegible,
}

impl Color {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Illegible,
            _ => panic!("Unrecognized char: {}", c),
        }
    }
}

fn min_instructions(barcode: &Vec<Color>) -> usize {
    let mut repeat_len = 1usize;
    loop {
        let mut repeat_vec = barcode[0..repeat_len].to_vec();
        if barcode
            .iter()
            .skip(repeat_len)
            .enumerate()
            .all(|(pos, val)| {
                if matches!(repeat_vec[pos % repeat_len], Color::Illegible) {
                    repeat_vec[pos % repeat_len] = val.clone();
                }
                (*val == repeat_vec[pos % repeat_len]) || (*val == Color::Illegible)
            })
        {
            break repeat_len;
        };
        repeat_len += 1;
    }
}

fn main() {
    let file_name = std::env::args().nth(1).expect("Usage: <binary> input.txt");
    let barcodes = FileReader::new(file_name.as_str())
        .map(|line| {
            line.chars()
                .map(|c| Color::from_char(c))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let num_instructions = barcodes
        .iter()
        .map(|barcode| min_instructions(barcode))
        .fold(0usize, |acc, val| acc + val);
    println!("Part 1: {} instructions needed", num_instructions);
    let overall_barcode = barcodes.into_iter().flatten().collect::<Vec<_>>();
    println!(
        "Part 2: {} overall instructions needed",
        min_instructions(&overall_barcode)
    );
}
