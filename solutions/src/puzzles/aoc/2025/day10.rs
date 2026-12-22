use std::cmp::min;

use itertools::max;
use regex::Regex;
use z3::{Optimize, Solver, ast::Int};

fn parse_input(input: String) -> Vec<(Vec<bool>, Vec<Vec<u32>>, Vec<u32>)> {
    let re_config = Regex::new(r"\[([#.]+)\]").unwrap();
    let re_buttons = Regex::new(r"\(([\d,]+)\)").unwrap();
    let re_joltage = Regex::new(r"\{([\d,]+)\}").unwrap();
    let mut machines = Vec::new();
    for line in input.lines() {
        let mut config = Vec::new();
        let mut buttons = Vec::new();
        let mut joltage = Vec::new();
        for s in line.split_ascii_whitespace() {
            if s.starts_with('[') {
                config = re_config.captures(s).unwrap()[1].chars()
                    .map(|c| if c == '#' {true} else {false}).collect();
            } else if s.starts_with('{') {
                joltage = re_joltage.captures(s).unwrap()[1].split(',')
                    .map(|x| x.parse::<u32>().unwrap()).collect();
            } else {
                buttons.push(re_buttons.captures(s).unwrap()[1].split(',')
                    .map(|x| x.parse::<u32>().unwrap()).collect());
            }
        }
        machines.push((config, buttons, joltage));
    }
    machines
}

fn brute_force(cur_index: usize, pressed: &mut [bool], wanted: &[bool], cur_config: &mut [bool], buttons: &[Vec<u32>]) -> u32 {
    if cur_index == buttons.len() {
        if cur_config == wanted {
            return pressed.iter().filter(|b| **b).count() as u32;
        }
        return u32::MAX;
    }
    let option_1 = brute_force(cur_index + 1, pressed, wanted, cur_config, buttons);
    pressed[cur_index] = true;
    for button in &buttons[cur_index] {
        cur_config[*button as usize] = !cur_config[*button as usize];
    }
    let option_2 = brute_force(cur_index + 1, pressed, wanted, cur_config, buttons);
    pressed[cur_index] = false;
    for button in &buttons[cur_index] {
        cur_config[*button as usize] = !cur_config[*button as usize];
    }
    min(option_1, option_2)
}

fn solve_part1(input: String) -> u32 {
    let machines = parse_input(input);
    let mut ans = 0;
    for (config, buttons, _) in machines {
        let mut pressed = vec![false; buttons.len()];
        let mut cur_config = vec![false; config.len()];
        ans += brute_force(0, &mut pressed, &config, &mut cur_config, &buttons);
    }
    ans
}

fn brute_force_joltage(cur_index: usize, presses: u32, cur_config: &mut [u32], buttons: &[Vec<u32>], max_joltage: u32) -> u32 {
    if cur_index == buttons.len() {
        if cur_config.iter().filter(|b| **b > 0).count() == 0 {
            return presses;
        }
        return u32::MAX;
    }
    let mut min_presses = brute_force_joltage(cur_index + 1, presses, cur_config, buttons, max_joltage);
    let mut pr_i = 0;
    'pr_i: while pr_i < max_joltage {
        for button in &buttons[cur_index] {
            if cur_config[*button as usize] == 0 {
                break 'pr_i;
            }
        }
        for button in &buttons[cur_index] {
            cur_config[*button as usize] -= 1;
        }
        pr_i += 1;
        let option = brute_force_joltage(
            cur_index + 1, 
            presses + pr_i,
            cur_config, 
            buttons,
            max_joltage,
        );
        min_presses = min(min_presses, option);
    }
    for button in &buttons[cur_index] {
        cur_config[*button as usize] += pr_i;
    }
    min_presses
}

fn z3(buttons: &[Vec<u32>], joltage: &[u32], max_joltage: u32) -> u64 {
    let solver = Optimize::new();
    let mut variables = Vec::new();
    for i in 0..buttons.len() {
        let b = Int::fresh_const(format!("button{i}").as_str());
        solver.assert(&b.ge(0));
        solver.assert(&b.le(max_joltage));
        variables.push(b);
    }
    for j in 0..joltage.len() {
        let mut sum = Int::from_i64(0);
        for i in 0..buttons.len() {
            if buttons[i].contains(&(j as u32)) {
                sum += &variables[i];
            }
        }
        solver.assert(&sum.eq(joltage[j]));
    }
    let mut button_presses = Int::from_i64(0);
    for b in variables {
        button_presses += &b;
    }
    solver.minimize(&button_presses);
    match solver.check(&[]) {
        z3::SatResult::Sat => {
            solver.get_model().unwrap().eval(&button_presses, true).unwrap().as_u64().unwrap()
        },
        _ => panic!()
    }
}

pub fn part2_slow(input: String) -> u32 {
    let machines = parse_input(input);
    let mut ans = 0;
    for (_, buttons, joltage) in machines {
        let max_joltage = joltage.iter().max().unwrap();
        let presses = brute_force_joltage(0, 0, &mut joltage.clone(), &buttons, *max_joltage);
        dbg!(presses);
        ans += presses;
    }
    ans
}

fn solve_part2(input: String) -> u64 {
    let machines = parse_input(input);
    let mut ans = 0;
    for (_, buttons, joltage) in machines {
        let max_joltage = joltage.iter().max().unwrap();
        let presses = z3(&buttons, &joltage, *max_joltage);
        dbg!(presses);
        ans += presses;
    }
    ans
}

// Adapters for the puzzle framework.
pub fn part1(input: &str) -> String {
    solve_part1(input.to_string()).to_string()
}
pub fn part2(input: &str) -> String {
    solve_part2(input.to_string()).to_string()
}
