use std::cmp::max;

fn solve_part1(input:String) -> i32 {
    let numbers_str = input.split(",").collect::<Vec<_>>();
    let mut numbers = numbers_str.into_iter().map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
    numbers.sort_by(|a, b| b.cmp(a));

    let mut ans = numbers[0];
    for i in 1..numbers.len() {
        if numbers[i] != numbers[i-1] {
            ans += numbers[i];
        }
    }
    return ans;
}

fn solve_part2(input:String) -> i32 {
    let numbers_str = input.split(",").collect::<Vec<_>>();
    let mut numbers = numbers_str.into_iter().map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
    numbers.sort();

    let mut ans = numbers[0];
    let mut crates = 1;
    for i in 1..numbers.len() {
        if numbers[i] != numbers[i-1] {
            ans += numbers[i];
            crates += 1;
            if crates == 20 {
                break;
            }
        }
    }
    return ans;
}

fn solve_part3(input:String) -> i32 {
    let numbers_str = input.split(",").collect::<Vec<_>>();
    let mut numbers = numbers_str.into_iter().map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
    numbers.sort();
    
    let mut sets = 1;
    let mut ans = 1;
    for i in 1..numbers.len() {
        if numbers[i] != numbers[i-1] {
            sets = 1;
        } else {
            sets += 1;
            ans = max(ans, sets);
        }
    }
    return ans;
}

// Adapters for the puzzle framework.
pub fn part1(input: &str) -> String {
    solve_part1(input.to_string()).to_string()
}
pub fn part2(input: &str) -> String {
    solve_part2(input.to_string()).to_string()
}
pub fn part3(input: &str) -> String {
    solve_part3(input.to_string()).to_string()
}
