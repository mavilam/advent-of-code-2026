use std::collections::HashMap;
use std::fs;

fn read_numbers(path: &str) -> Result<Vec<i32>, String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    content
        .lines()
        .map(|line| line.parse::<i32>().map_err(|e| e.to_string()))
        .collect()
}

fn solve(numbers: Vec<i32>) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::new();
    for n in numbers {
        let ocurrences = map.get(&n).unwrap_or(&0);
        map.insert(n, ocurrences + 1);
    }

    let mut list: Vec<(&i32, &i32)> = map.iter().collect();
    list.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));

    // I'm assuming that the challenge has at least 3 numbers
    // for the sake of brevity
    let mut result = 1;
    for i in 0..3 {
        result = result * list[i].0
    }
    result
}

fn main() -> Result<(), String> {
    let numbers = read_numbers("src/input.txt")?;
    let result = solve(numbers);
    println!("{result}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_multiplies_three_most_frequent() {
        // counts: 7 -> 5, 5 -> 4, 3 -> 3, 2 -> 2
        let numbers = vec![2, 2, 3, 3, 3, 5, 5, 5, 5, 7, 7, 7, 7, 7];
        assert_eq!(solve(numbers), 7 * 5 * 3);
    }
}
