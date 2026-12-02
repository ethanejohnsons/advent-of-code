use std::collections::HashMap;
use std::cmp::Ordering;

fn read_input() -> String {
    std::fs::read_to_string("src/day01/input").expect("input is missing.")
}

fn largest_first(a: &[i32; 2], b: &[i32; 2]) -> Ordering {
    b[1].cmp(&a[1])
}

fn main() {
    let input = read_input();
    let lines = input.lines();
    let mut numbers: HashMap<i32, i32> = HashMap::new();

    // Iterate and find how common each value is.
    for line in lines {
        let key: i32 = line
            .parse::<i32>()
            .expect("only numbers are allowed.");

        let value: i32 = numbers
            .get(&key)
            .copied()
            .unwrap_or(0);

        numbers.insert(key, value + 1);
    }

    // Find the top three most common numbers
    let mut map: Vec<[i32; 2]> = Vec::new();

    // I'm doing a conversion step here due to my unfamiliarity with Rust types...
    for (&key, &value) in numbers.iter() {
        map.push([ key, value ]);
    }

    // Multiply the top three numbers together.
    map.sort_by(largest_first);
    let mut answer1 = 1;
    for i in 0..3 {
        answer1 *= map.get(i).expect("expected numeric value.")[0];
    }

    // Multiply the bottom three numbers together.
    map.reverse();
    let mut answer2 = 1;
    for i in 0..3 {
        answer2 *= map.get(i).expect("expected numeric value.")[0];
    }

    println!("Part 1 Answer: {answer1}");
    println!("Part 2 Answer: {answer2}");
}