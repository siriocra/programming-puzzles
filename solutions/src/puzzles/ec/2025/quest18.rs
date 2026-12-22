use std::{cmp::Reverse, collections::{HashMap, VecDeque}};

use priority_queue::PriorityQueue;
use regex::Regex;

fn parse_plant(line: &str) -> (i32, i32) {
    let re = Regex::new(r"Plant (\d+) with thickness (-?\d+):").unwrap();
    let captures = re.captures(&line).unwrap();
    return (
        captures[1].parse::<i32>().unwrap(), 
        captures[2].parse::<i32>().unwrap(),
    )
}

fn parse_free_branch(line: &str) -> i32 {
    let re = Regex::new(r"- free branch with thickness (-?\d+)").unwrap();
    let captures = re.captures(&line).unwrap();
    return captures[1].parse::<i32>().unwrap();
}

fn parse_branch(line: &str) -> (i32, i32) {
    let re = Regex::new(r"- branch to Plant (\d+) with thickness (-?\d+)").unwrap();
    let captures = re.captures(&line).unwrap();
    return (
        captures[1].parse::<i32>().unwrap(), 
        captures[2].parse::<i32>().unwrap(),
    )
}
struct Graph {
    vertices: HashMap<i32, i32>, 
    edges: HashMap<i32, Vec<(i32, i32)>>,
    last_plant: i32,
}

fn parse_input(input: String) -> (Graph, Vec<Vec<i32>>) {
    let mut vertices: HashMap<i32, i32> = HashMap::new();
    let mut edges: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
    let mut cur_plant = 0;
    let mut test_cases = Vec::new();
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        if !line.contains("-") && line.contains("Plant") {
            let (new_plant, thickness) = parse_plant(line);
            vertices.insert(new_plant, thickness);
            cur_plant = new_plant;
        } else if line.contains("free") {
            let thickness= parse_free_branch(line);
            edges.entry(0).or_insert(Vec::new()).push((cur_plant, thickness));
        } else if line.contains("branch"){
            let (new_plant, thickness) = parse_branch(line);
            edges.entry(new_plant).or_insert(Vec::new()).push((cur_plant, thickness));
        } else {
            // test case
            test_cases.push(line.split(' ').map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>());
        }
    }
    vertices.insert(0, 1);
    return (Graph{vertices: vertices, edges: edges, last_plant: cur_plant}, test_cases);
}

fn activate(plant: i32, graph: &mut Graph, test: Option<&Vec<i32>>) -> i32 {
    let mut cur_energy = HashMap::new();
    if test.is_none() {
        cur_energy.insert(plant, 1);
    } else {
        for (new_v, thickness) in graph.edges.get(&0).unwrap() {
            if test.unwrap()[(*new_v - 1) as usize] == 1 {
                *cur_energy.entry(*new_v).or_insert(0) += *thickness;
                /*if cur_energy.get(new_v).unwrap() >= graph.vertices.get(new_v).unwrap() {
                    queue.push(*new_v, Reverse(*cur_energy.get(new_v).unwrap()));
                }*/
            }
        }
    }
    for v in 0i32..graph.vertices.len() as i32 {
        if *cur_energy.entry(v).or_insert(0) < *graph.vertices.get(&v).unwrap() {
            cur_energy.entry(v).and_modify(|e| { *e = 0 } );
            continue;
        }
        for (new_v, thickness) in graph.edges.entry(v).or_insert(Vec::new()) {
            *cur_energy.entry(*new_v).or_insert(0) += *thickness * cur_energy.get(&v).unwrap();
            /*if cur_energy.get(new_v).unwrap() >= graph.vertices.get(new_v).unwrap() {
                queue.push(*new_v, Reverse(*cur_energy.get(new_v).unwrap()));
            }*/
        }
    }
    let last_plant = graph.last_plant;
    let energy = *cur_energy.get(&last_plant).unwrap();
    if energy >= *graph.vertices.get(&last_plant).unwrap() {
        return energy;
    }
    return 0;
}

fn find_min_path(v: i32, cur_energy: i32, graph: &Graph, test: Option<&Vec<i32>>) -> (i32, Vec<i32>) {
    if v == graph.last_plant {
        return (cur_energy, vec![v]);
    } else {
        let mut min_energy = 1_000_000_000;
        let mut min_path = Vec::new();
        for (new_v, thickness) in graph.edges.get(&v).unwrap() {
            if v == 0 && test.is_some() && test.unwrap()[(*new_v - 1) as usize] == 0 {
                continue;
            }
            let (energy, mut path) = find_min_path(*new_v, cur_energy * *thickness, graph, test);
            if min_energy > energy {
                min_energy = energy;
                path.push(v);
                min_path = path;
            }
        }
        return (min_energy, min_path);
    }
}

fn solve_part1(input: String) -> i32 {
    let (mut graph, _) = parse_input(input);
    return activate(0, &mut graph, Option::None);
}

fn solve_part2(input: String) -> i64 {
    let (mut graph, test_cases) = parse_input(input);
    let mut ans: i64 = 0;
    for test in test_cases {
        let energy = activate(0, &mut graph, Some(&test));
        println!("{}", energy);
        ans += energy as i64;
    }
    return ans;
}

fn solve_part3(input: String) -> i64 {
    let (mut graph, test_cases) = parse_input(input);
    let mut optimal = vec![1; test_cases[0].len()];
    let mut optimal_energy = activate(0, &mut graph, Some(&optimal));
    loop {
        let (energy, min_path) = find_min_path(0, 1, &mut graph, Some(&optimal));
        let remove_v = min_path[min_path.len() - 2];
        optimal[(remove_v - 1) as usize] = 0;
        let changed_energy = activate(0, &mut graph, Some(&optimal));
        if changed_energy >= optimal_energy {
            optimal_energy = changed_energy;
        } else {
            optimal[(remove_v - 1) as usize] = 1;
            break;
        }
    }
    
    let mut ans: i64 = 0;
    for test in test_cases {
        let energy = activate(0, &mut graph, Some(&test));
        if energy > 0 {
            ans += (optimal_energy - energy) as i64;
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
