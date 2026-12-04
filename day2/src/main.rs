use std::{collections::HashMap, fs::File, io::Read};
use std::str::Lines;

fn part1_solution(lines: &mut Lines<'_>) -> Vec<u32> {
    let distances = HashMap::from([
        ('r', HashMap::from([
            ('r', 6),
            ('o', 1),
            ('y', 2),
            ('g', 3),
            ('b', 4),
            ('v', 5)
        ])),
        ('o', HashMap::from([
            ('r', 5),
            ('o', 6),
            ('y', 1),
            ('g', 2),
            ('b', 3),
            ('v', 4)
        ])),
        ('y', HashMap::from([
            ('r', 4),
            ('o', 5),
            ('y', 6),
            ('g', 1),
            ('b', 2),
            ('v', 3)
        ])),
        ('g', HashMap::from([
            ('r', 3),
            ('o', 4),
            ('y', 5),
            ('g', 6),
            ('b', 1),
            ('v', 2)
        ])),
        ('b', HashMap::from([
            ('r', 2),
            ('o', 3),
            ('y', 4),
            ('g', 5),
            ('b', 6),
            ('v', 1)
        ])),
        ('v', HashMap::from([
            ('r', 1),
            ('o', 2),
            ('y', 3),
            ('g', 4),
            ('b', 5),
            ('v', 6)
        ])),
    ]);

    let mut answers: Vec<u32> = vec![];
    for line in lines {
        let mut accumulator = 0;
        let mut first = 'r';
        let mut second;
        for c in line.chars() {
            second = c;

            let first_lookup = distances.get(&first).unwrap();
            let second_lookup = first_lookup.get(&second).unwrap();
            accumulator += second_lookup;

            first = c;
        }
        answers.push(accumulator);
    }

    answers
}

fn main() -> std::io::Result<()> {
    let mut file = File::open("./input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mut lines = contents.lines();

    let part1_result: Vec<u32> = part1_solution(&mut lines);
    println!("{:?}", part1_result);

    Ok(())
}
