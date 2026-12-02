/// The Wobbly Crate Counter
/// A warehouse starts with 0 crates. Each line in its log tells you how many crates arrived (+3) or left (-1).
/// ```
/// +3
/// -1
/// +4
/// -5
/// ```
/// Part 1. What’s the final crate count? The example answer is 1.
///
/// Part 2. What’s the highest crate count at any point, including the starting count of zero? The example answer is 6.

fn main() {
    let input = "+3\n-1\n+4\n-5";

    let mut total: i32 = 0;
    let mut highest: i32 = 0;

    for line in input.lines() {
        total += line
            .parse::<i32>()
            .expect("expected a signed integer");

        highest = highest.max(total);
    }

    println!("Part 1 Answer: {}", total);
    println!("Part 2 Answer: {}", highest);
}
