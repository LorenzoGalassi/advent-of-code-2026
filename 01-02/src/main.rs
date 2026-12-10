use std::fs;
use std::collections::HashSet;

fn main() {

    // PART 1s
    
    let content = fs::read_to_string("./input.txt")
        .expect("Unable to read file");

    let numbers: Vec<i32> = content
    .lines()
    .map(|line| line.parse().expect("Line is not a number"))
    .collect();

    let mut touples: Vec<(i32, usize)> = numbers
    .iter()
    .map(|&n| (n, numbers.iter().filter(|&&x| x == n).count()))
    .collect();

    let unique_touples: HashSet<(i32, usize)> = touples.into_iter().collect();
    touples = unique_touples.into_iter().collect();

    touples.sort_by_key(|pair| pair.1);

    let last_three_touples = &touples[touples.len() - 3..];
    let mut count = 1;
    
    for pair in last_three_touples {
        count = count * pair.0;
    }

    println!("{:?}", count); 

    // PART 2

    let first_three_touples = &touples[..3];
    let mut count = 1;
    
    for pair in first_three_touples {
        count = count * pair.0;
    }

    println!("{:?}", count); 
}