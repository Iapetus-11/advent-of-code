use std::fs::File;
use std::io::Read;

const WAYPOINTS: &str = "roygbv";

fn main() {
    let mut input = String::new();
    File::open("input.txt")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();

    let program = ['r'].into_iter().chain(input.chars()).collect::<Vec<_>>();

    let part_1 = part_1(&program);
    println!("part 1: {part_1}");

    let part_2 = part_2(&program);
    println!("part 2: {part_2}");
}

fn part_1(program: &[char]) -> i32 {
    let mut total_distance = 0;

    for (previous, next) in program.iter().zip(program.iter().skip(1)) {
        let distance = distance(*previous, *next);
        total_distance += distance;
    }

    total_distance
}

fn part_2(program: &[char]) -> i32 {
    let mut program = program.to_vec();

    let mut target = vec![];
    let mut current = 'r';
    while !program.is_empty() {
        let mut furthest_waypoints = WAYPOINTS.chars().collect::<Vec<_>>();
        furthest_waypoints.retain(|waypoint| program.contains(waypoint));
        furthest_waypoints.sort_by_key(|waypoint| distance(current, *waypoint));

        let Some(furthest) = furthest_waypoints.last().copied() else {
            break;
        };
        let furthest_idx = program
            .iter()
            .position(|waypoint| *waypoint == furthest)
            .unwrap();
        program.remove(furthest_idx);
        target.push(furthest);
        current = furthest;
    }

    part_1(&target)
}

fn distance(previous: char, next: char) -> i32 {
    let previous_idx = WAYPOINTS.find(previous).unwrap_or_default() as i32;

    let Some(next_idx) = WAYPOINTS.find(next).map(|idx| idx as i32) else {
        return 0;
    };

    let distance = next_idx - previous_idx;
    match distance {
        distance @ ..=0 => distance + WAYPOINTS.len() as i32,
        distance => distance,
    }
}
