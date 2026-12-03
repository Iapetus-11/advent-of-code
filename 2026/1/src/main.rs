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

    let sorted_ids_by_count = get_sorted_ids_by_count(&ids);

    part_1(&sorted_ids_by_count);
    part_2(&sorted_ids_by_count);
}

fn part_1(counts: &[(u64, u64)]) {
    let mut counts = counts.to_vec();
    counts.reverse();

    let answer: u64 = counts.into_iter().take(3).map(|(id, _)| id).product();
    println!("part 1: {answer}");
}

fn part_2(counts: &[(u64, u64)]) {
    let answer: u64 = counts.iter().take(3).map(|(id, _)| id).product();
    println!("part 2: {answer}");
}

fn get_sorted_ids_by_count(ids: &[u64]) -> Vec<(u64, u64)> {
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
