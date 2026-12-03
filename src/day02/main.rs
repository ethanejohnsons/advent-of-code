const SEQUENCE: &str = "roygbv";

fn read_input() -> String {
    std::fs::read_to_string("src/day02/input").expect("input is missing.")
}

fn find_index(c: char) -> i32 {
    SEQUENCE
        .find(c)
        .map(|i | i as i32)
        .unwrap()
}

fn find_char(i: i32) -> char {
    SEQUENCE
        .chars()
        .nth(i as usize)
        .unwrap()
}

fn calc_dist(start: char, target: char) -> i32 {
    (find_index(target) - find_index(start) - 1).rem_euclid(6) + 1
}

fn furthest_letter(start: char, input: &mut String) -> char {
    let mut furthest_possible: i32 = 0;

    // Iterate and find the furthest possible index.
    for target in input.chars() {
        let dist = calc_dist(start, target);

        if dist > furthest_possible {
            furthest_possible = dist;
        }
    }

    // Convert the calculated index into the result.
    let index = find_index(start);
    let result = find_char((index + furthest_possible).rem_euclid(6));

    // Remove the used result from the original input.
    *input = input.replacen(result, "", 1);

    return result;
}

fn main() {
    let mut input = read_input();
    let mut position: char = 'r';
    let mut total_dist = 0;

    for target in input.chars() {
        total_dist += calc_dist(position, target);
        position = target;
    }

    println!("Part 1 Answer: {}", total_dist);

    position = 'r';
    total_dist = 0;

    while input.len() > 0 {
        let next = furthest_letter(position, &mut input);
        total_dist += calc_dist(position, next);
        position = next;
    }

    println!("Part 2 Answer: {}", total_dist);
}