use std::{
    fs::File,
    io::BufRead,
    io::BufReader,
    cmp::Reverse
};

fn main() {
    // read in the input text file
    let _source_file = file!();
    // split the path to get the directory of the source file
    let source_dir = std::path::Path::new(_source_file).parent().unwrap();
    // append the relative path to the input file to the source directory
    let input_path = source_dir.join("../example_data/part1.txt");
    let reader = BufReader::new(File::open(&input_path).unwrap());

    let mut count_hashmap = std::collections::HashMap::new();

    for line in reader.lines() {
        match line.unwrap().parse::<i32>() {
            Ok(num) => {
                *count_hashmap.entry(num).or_insert(0) += 1;
            }
            Err(_) => {
                eprintln!("Error parsing line as integer");
                continue;
            }
        };
    }
    let mut entries: Vec<_> = count_hashmap.iter().collect();
    // part 1
    entries.sort_by_key(|&(_, value)| Reverse(*value));
    let top_three = entries[..3].to_vec();
    println!("Part 1: {:?}", top_three.iter().map(|kv|kv.0).product::<i32>());

    // part 2
    entries.sort_by_key(|&(_, value)| *value);
    let top_three = entries[..3].to_vec();
    println!("Part 2: {:?}", top_three.iter().map(|kv|kv.0).product::<i32>());
}
