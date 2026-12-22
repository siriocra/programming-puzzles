use std::cmp::max;
use std::cmp::min;

fn solve_part1(input:String) -> String {
    let split = input.split("\n").collect::<Vec<_>>();
    let names = split[0].split(",").collect::<Vec<_>>();
    let movements = split[2].split(",");
    let max_ind = names.len() as i32 - 1;

    let mut index = 0;
    for movement in movements {
        let movement_dir = movement.chars().next().unwrap();
        let index_diff_chr = &movement[1..movement.len()];
        let index_diff = index_diff_chr.parse::<i32>().unwrap();

        let mut dir = 1;
        if movement_dir == 'L' {
            dir = -1;
        }
        index += dir * index_diff;
        index = max(index, 0);
        index = min(index, max_ind);
    }
    let uindex:usize = index.try_into().unwrap();
    names[uindex].to_string()
}

fn solve_part2(input:String) -> String {
    let split = input.split("\n").collect::<Vec<_>>();
    let names = split[0].split(",").collect::<Vec<_>>();
    let movements = split[2].split(",");
    let max_ind = names.len() as i32 - 1;

    let mut index = 0;
    for movement in movements {
        let movement_dir = movement.chars().next().unwrap();
        let index_diff_chr = &movement[1..movement.len()];
        let index_diff = index_diff_chr.parse::<i32>().unwrap();

        let mut dir = 1;
        if movement_dir == 'L' {
            dir = -1;
        }
        index += dir * index_diff;
        index = (index + max_ind + 1) % (max_ind + 1);
    }
    let uindex:usize = index.try_into().unwrap();
    names[uindex].to_string()
}

fn solve_part3(input:String) -> String {
    let split = input.split("\n").collect::<Vec<_>>();
    let mut names = split[0].split(",").collect::<Vec<_>>();
    let movements = split[2].split(",");
    let max_ind = names.len() as i32 - 1;

    for movement in movements {
        let movement_dir = movement.chars().next().unwrap();
        let index_diff_chr = &movement[1..movement.len()];
        let index_diff = index_diff_chr.parse::<i32>().unwrap();

        let mut dir = 1;
        if movement_dir == 'L' {
            dir = -1;
        }
        let mut index = (dir * index_diff) % (max_ind + 1);
        index = (index + max_ind + 1) % (max_ind + 1);
        names.swap(0, index as usize);
    }
    names[0].to_string()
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
