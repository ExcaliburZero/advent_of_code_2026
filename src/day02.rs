use std::{
    collections::HashMap,
    io::{self, BufRead, BufReader},
};

use crate::day::Day;

pub struct Day02 {}

impl Day for Day02 {
    fn solve_1(&self) -> String {
        let instructions = parse_inputs(&mut BufReader::new(io::stdin()));

        let mut traveled = 0;
        let mut current = 0;
        for &dest in instructions.iter() {
            if dest <= current {
                traveled += dest + 6 - current;
            } else {
                traveled += dest - current
            }

            current = dest;
        }

        format!("{}", traveled)
    }

    fn solve_2(&self) -> String {
        let instructions = parse_inputs(&mut BufReader::new(io::stdin()));

        let mut counts: HashMap<i32, i32> = HashMap::new();
        for &instruction in instructions.iter() {
            *counts.entry(instruction).or_insert(0) += 1;
        }

        let mut traveled: i32 = 0;
        let mut current: i32 = 0;
        while !counts.is_empty() {
            for offset in 0..6 {
                let best_match = (current - offset).rem_euclid(6);
                if let Some(&c) = counts.get(&best_match) {
                    let distance = if best_match <= current {
                        (best_match + 6 - current) + ((c - 1) * 6)
                    } else {
                        (best_match - current) + ((c - 1) * 6)
                    };
                    traveled += distance;

                    counts.remove(&best_match);
                    current = best_match;
                    break;
                }
            }
        }

        format!("{}", traveled)
    }
}

fn parse_inputs<T: std::io::Read>(reader: &mut BufReader<T>) -> Vec<i32> {
    let mut mapping: HashMap<char, i32> = HashMap::new();
    mapping.insert('r', 0);
    mapping.insert('o', 1);
    mapping.insert('y', 2);
    mapping.insert('g', 3);
    mapping.insert('b', 4);
    mapping.insert('v', 5);

    let line = reader.lines().next().unwrap().unwrap();

    line.chars().map(|c| *mapping.get(&c).unwrap()).collect()
}
