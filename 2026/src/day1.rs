use std::collections::HashMap;
use std::fs;

pub fn run() {
    println!("Day 1");
    part1();
    part2();
}

pub fn part1() {
    let text = fs::read_to_string("inputs/day1.txt").expect("Could not read day1.txt");
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for line in text.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }

    let mut count_results: Vec<(&str, u32)> = counts.into_iter().collect();
    count_results.sort_by_key(|&(_, v)| std::cmp::Reverse(v));

    let mut result: u32 = 1;
    for (k, _) in count_results.iter().take(3) {
        result *= k.parse::<u32>().unwrap();
    }
    println!("Part 1: {}", result);
}

pub fn part2() {
    let text = fs::read_to_string("inputs/day1.txt").expect("Could not read day2.txt");
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for line in text.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }

    let mut count_results: Vec<(&str, u32)> = counts.into_iter().collect();
    count_results.sort_by_key(|&(_, v)| v);

    let mut result: u32 = 1;
    for (k, _) in count_results.iter().take(3) {
        result *= k.parse::<u32>().unwrap();
    }
    println!("Part 2: {}", result);
}
