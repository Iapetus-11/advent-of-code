use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

fn main() {
    let mut input = String::new();
    File::open("input.txt")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();

    let ids = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect::<Vec<_>>();

    part_1(&ids);
    part_2(&ids);
}

fn part_1(ids: &[u64]) {
    let mut counts = count_ids(ids);
    counts.reverse();

    let answer = counts
        .into_iter()
        .take(3)
        .fold(1, |acc, (id, count)| id * acc);
    println!("part 1: {answer}");
}

fn part_2(ids: &[u64]) {
    let counts = count_ids(ids);

    let answer = counts
        .into_iter()
        .take(3)
        .fold(1, |acc, (id, count)| id * acc);

    println!("part 2: {answer}");
}

fn count_ids(ids: &[u64]) -> Vec<(u64, u64)> {
    let mut counts = HashMap::new();
    for id in ids {
        counts
            .entry(*id)
            .and_modify(|count| {
                *count += 1;
            })
            .or_insert(1);
    }
    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(id, count)| *count);
    counts
}
