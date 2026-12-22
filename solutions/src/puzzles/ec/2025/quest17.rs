use std::cmp::{Reverse, max};

use array2d::Array2D;
use priority_queue::PriorityQueue;

fn parse_input(input: String) -> ((usize, usize), Vec<Vec<u32>>, (usize, usize)) {
    let mut numbers = Vec::new();
    let mut volcano = (0, 0);
    let mut start = (0, 0);
    for line in input.lines() {
        if line.contains('@') {
            numbers.push(line.replace('@', "0").chars().map(|c| c.to_digit(10).unwrap()).collect::<Vec<_>>());
            for j in 0..numbers[0].len()-1 {
                if numbers[numbers.len()-1][j] == 0 {
                    volcano = (numbers.len() - 1, j);
                }
            }
        } else if line.contains('S') {
            numbers.push(line.replace('S', "0").chars().map(|c| c.to_digit(10).unwrap()).collect::<Vec<_>>());
            for j in 0..numbers[0].len()-1 {
                if numbers[numbers.len()-1][j] == 0 {
                    start = (numbers.len() - 1, j);
                }
            }
        } else {
            numbers.push(line.chars().map(|c| c.to_digit(10).unwrap()).collect::<Vec<_>>());
        }
    }
    return (volcano, numbers, start);
}

fn inside(point: &(usize, usize), volcano: &(usize, usize), radius: i32) -> bool {
    return (volcano.0 as i32 - point.0 as i32) * (volcano.0 as i32 - point.0 as i32) as i32 + (volcano.1 as i32 - point.1 as i32) * (volcano.1 as i32 - point.1 as i32) <= radius * radius;
}

fn solve_part1(input: String) -> i32 {
    let (volcano, numbers, _) = parse_input(input);
    println!("volcano {} {}", volcano.0, volcano.1);
    let radius = 10;
    let mut ans: i32 = 0;
    for i in 0..numbers.len() {
        for j in 0..numbers[0].len() {
            if inside(&(i, j), &volcano, radius) {
                ans += numbers[i][j] as i32;
            }
        }
    }
    return ans;
}

fn solve_part2(input: String) -> i32 {
    let (volcano, numbers, _) = parse_input(input);
    let radius = max(volcano.0, volcano.1);
    let mut max_destruction = 0;
    let mut max_desturction_r = 0;
    for r in 1i32..radius as i32 {
        let mut ans: i32 = 0;
        for i in 0..numbers.len() {
            for j in 0..numbers[0].len() {
                if inside(&(i, j), &volcano, r)
                    && !inside(&(i, j), &volcano, r - 1){
                    ans += numbers[i][j] as i32;
                }
            }
        }
        if max_destruction < ans {
            max_destruction = ans;
            max_desturction_r = r;
        }
    }
    return max_destruction * max_desturction_r;
}

fn calc_distance(radius: i32, volcano: &(usize, usize), start: &(usize, usize), numbers: &Vec<Vec<u32>>) -> (Array2D<u32>, Array2D<char>) {
    let mut queue = PriorityQueue::new();
    let (h, w) = (numbers.len(), numbers[0].len());
    let mut distance = Array2D::filled_with(1_000_000, h, w);
    let mut path = Array2D::filled_with('.', h, w);
    distance[*start] = 0;
    let neighbors: [(i32, i32); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

    queue.push(*start, Reverse(0));
    while !queue.is_empty() {
        let (p, _p_dist) = queue.pop().unwrap();
        if p.0 == volcano.0 {
            if p.1 < volcano.1 {
                path[p] = 'L';
            } else {
                path[p] = 'R';
            }
        }
        for (dx, dy) in neighbors {
            if 0i32 > (p.0 as i32 + dx) || (p.0 as i32 + dx) >= h as i32 
                || 0i32 > (p.1 as i32 + dy) || (p.1 as i32 + dy) >= w as i32 {
                    continue;
            }
            let new_p = ((p.0 as i32 + dx) as usize, (p.1 as i32 + dy) as usize);
            if inside(&new_p, &volcano, radius) {
                continue;
            }
            if distance[new_p] > distance[p] + numbers[new_p.0][new_p.1] {
                distance[new_p] = distance[p] + numbers[new_p.0][new_p.1];
                path[new_p] = path[p];
                if queue.contains(&new_p) {
                    queue.change_priority(&new_p, Reverse(distance[new_p]));
                } else {
                    queue.push(new_p, Reverse(distance[new_p]));
                }
            }
        }
    }
    return (distance, path);
}

fn is_surrounded(radius: i32, volcano: &(usize, usize), start: &(usize, usize), numbers: &Vec<Vec<u32>>) -> (bool, i32) {
    let available_time = (radius + 1) as u32 * 30;
    let (distance, path) = calc_distance(radius, volcano, start, numbers);
    let mut time = 1000000;
    let neighbors: [(i32, i32); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];
    for i in 1..numbers.len()-1 {
        for j in 1..numbers[0].len()-1 {
            if path[(i, j)] == 'L' {
                for (dx, dy) in neighbors {
                    let new_coords = ((i as i32 + dx) as usize, (j as i32 + dy) as usize);
                    if path[new_coords] == 'R' {
                        if time > distance[(i, j)] + distance[new_coords] {
                            time = distance[(i, j)] + distance[new_coords];
                        }
                    }
                }
            }
        }
    }
    return (time < available_time, time as i32);
}

fn solve_part3(input: String) -> i32 {
    let (volcano, numbers, start) = parse_input(input);
    let radius = max(volcano.0, volcano.1);
    let mut min_time = 1000000;
    let mut min_time_r = 0;
    for r in 1i32..radius as i32 {
        let (success, time) = is_surrounded(r, &volcano, &start, &numbers);
        if success && min_time > time {
            min_time = time;
            min_time_r = r;
            break;
        }
    }
    println!("{}", min_time_r);
    return min_time * min_time_r;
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
