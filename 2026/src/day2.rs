use std::fs;
use std::collections::HashMap;

pub fn run() {
    println!("Day 2");
    let text = fs::read_to_string("inputs/day2.txt").expect("Missing day 2");
    part1(&text);
    part2(&text);
}

fn score(text: &str) -> i32{
    let mut result = 0;
    let mut prior = 'r';
    let map: HashMap<char, i32> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    for c in text.trim().chars(){
        let from = map[&prior];
        let to = map[&c];
        result += if to == from { 6 } else { (to - from).rem_euclid(6) };
        prior = c;
    }
    result
}

fn part1(text: &str) {
    let result = score(text);
    println!("Part 1: {}", result);
}

fn part2(text: &str) {
    let mut letter_counts: HashMap<char, i32> = HashMap::new();
    for c in text.trim().chars() {
        *letter_counts.entry(c).or_insert(0) += 1;
    }
    let mut revised_str = String::new();
    for c in "rvbgyo".chars() {
        let count = letter_counts.get(&c).copied().unwrap_or(0);
        for _ in 0..count {
            revised_str.push(c);
        }
    }
    let result = score(&revised_str);
    println!("Part 2: {}", result);
}
