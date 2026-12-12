use std::fs;

fn distance(from: usize, to: usize) -> usize {
    if from < to {
        to - from
    } else if from == to {
        6
    } else {
        6 - (from - to)
    }
}

fn main() {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];

    let content = fs::read_to_string("./input.txt").expect("Unable to read file");
    let program = content.trim();

    let mut current_index: usize = 0;
    let mut total: usize = 0;

    for letter in program.chars() {
        let target_index = colors
            .iter()
            .position(|&c| c == letter)
            .expect("Unknown color in program");

        let step = distance(current_index, target_index);
        total += step;

        current_index = target_index;
    }

    println!("Total distance: {}", total);
}
