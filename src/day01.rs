use std::{
    collections::HashMap,
    io::{self, BufRead, BufReader},
};

use crate::day::Day;

pub struct Day01 {}

impl Day for Day01 {
    fn solve_1(&self) -> String {
        let numbers = parse_inputs(&mut BufReader::new(io::stdin()));

        let mut number_counts: HashMap<u32, u32> = HashMap::new();
        for &number in numbers.iter() {
            *number_counts.entry(number).or_insert(0) += 1;
        }

        let mut numbers_and_counts: Vec<(u32, u32)> =
            number_counts.iter().map(|(a, b)| (*a, *b)).collect();

        numbers_and_counts.sort_by_key(|(_, b)| *b);

        let len = numbers_and_counts.len();
        let result = numbers_and_counts[len - 1].0
            * numbers_and_counts[len - 2].0
            * numbers_and_counts[len - 3].0;

        format!("{}", result)
    }

    fn solve_2(&self) -> String {
        let numbers = parse_inputs(&mut BufReader::new(io::stdin()));

        let mut number_counts: HashMap<u32, u32> = HashMap::new();
        for &number in numbers.iter() {
            *number_counts.entry(number).or_insert(0) += 1;
        }

        let mut numbers_and_counts: Vec<(u32, u32)> =
            number_counts.iter().map(|(a, b)| (*a, *b)).collect();

        numbers_and_counts.sort_by_key(|(_, b)| *b);

        let result = numbers_and_counts[0].0 * numbers_and_counts[1].0 * numbers_and_counts[2].0;

        format!("{}", result)
    }
}

fn parse_inputs<T: std::io::Read>(reader: &mut BufReader<T>) -> Vec<u32> {
    reader
        .lines()
        .map(|line| line.unwrap().parse().unwrap())
        .collect()
}
