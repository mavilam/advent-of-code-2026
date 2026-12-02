use std::fs;

fn read_input(path: &str) -> Result<Vec<char>, String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    Ok(content.trim().chars().collect())
}

fn solve(map: Vec<char>, program: Vec<char>) -> i32 {
    let mut result = 0;
    let mut position = 0;

    for step in program {
        loop {
            result += 1;

            if position >= map.len() - 1 {
                position = 0;
            } else {
                position += 1;
            }

            if map[position] == step {
                break;
            }
        }
    }
    result
}

fn main() -> Result<(), String> {
    let map: Vec<char> = "roygbv".chars().collect();
    let program = read_input("src/input.txt")?;
    let result = solve(map, program);
    println!("{result}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        let program = "roygbv".chars().collect();
        let map = "roygbv".chars().collect();
        assert_eq!(solve(map, program), 11);
    }
}
