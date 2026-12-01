use std::fs::File;
use std::io::Read;

fn main() -> std::io::Result<()> {
    let mut file = File::open("./input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let lines = contents.lines();

    let idxs: Vec<usize> = lines.map(|n| n.parse::<usize>().unwrap()).collect();

    println!("{:?}", idxs);

    let max: usize = idxs.iter().max().unwrap().to_owned();
    let mut arr: Vec<i32> = vec![0; max + 1];

    for elem in idxs.iter() {
        arr[*elem] += 1;
    }

    let mut accumulator = 1;
    for _ in 0..3 {
        let index_of_max: usize = arr
            .iter()
            .enumerate()
            .max_by_key(|&(_, value)| value)
            .map(|(index, _)| index).unwrap();

        accumulator *= index_of_max;
        arr[index_of_max] = -1000;
    }

    println!("{}", accumulator);

    Ok(())
}
