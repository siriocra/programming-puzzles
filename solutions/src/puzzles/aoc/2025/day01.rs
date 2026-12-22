use regex::Regex;

fn parse_line(line: &str) -> (i32, i32) {
    let re = Regex::new(r"([LR])(\d+)$").unwrap();
    let captures = re.captures(&line).unwrap();
    let mut direction = 1;
    if captures[1].contains('L') {
        direction = -1;
    }
    return (
        direction,
        captures[2].parse::<i32>().unwrap(),
    );
}

fn solve_part1(input: String) -> i32 {
    let mut start = 50;
    let max_num = 100;
    let mut ans = 0;
    for line in input.lines() {
        let (d, shift) = parse_line(line);
        start = (start + d * shift + max_num) % max_num;
        if start == 0 {
            ans += 1;
        }
    }
    return ans;
}

fn solve_part2(input: String) -> i32 {
    let mut start = 50;
    let max_num = 100;
    let mut ans = 0;
    for line in input.lines() {
        let (d, shift) = parse_line(line);
        if start == 0 && d == -1 {
            ans -= 1;
        }
        let mut times = 0;
        if start + d * shift <= 0 || start + d * shift >= max_num {
            if start + d * shift <= 0 {
                times = -((start + d * shift) / max_num) + 1;
            } else {
                times = (start + d * shift) / max_num;
            }
        }
        ans += times;
        start = (start + d * shift + max_num * times) % max_num;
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
