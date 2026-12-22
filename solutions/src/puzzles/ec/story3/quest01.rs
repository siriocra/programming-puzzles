use std::collections::HashMap;

use regex::Regex;

fn color_to_binary(color: &str) -> i32 {
    let mut res = 0;
    for c in color.chars() {
        let digit = i32::from(c.is_uppercase());
        res = res * 2 + digit;
    }
    res
}

fn parse_input(input: &str) -> Vec<(i32, i32, i32, i32, i32)> {
    let re = Regex::new(r"(\d+):([Rr]+) ([Gg]+) ([Bb]+) ?([Ss]+)?$").unwrap();
    let mut results = Vec::new();
    for line in input.lines() {
            let captures = re.captures(&line).unwrap();
        results.push((
            captures[1].parse::<i32>().unwrap(),
            color_to_binary(&captures[2]),
            color_to_binary(&captures[3]),
            color_to_binary(&captures[4]),
            color_to_binary(captures.get(5).map_or("", |m| m.as_str())),
        ));
    }
    results
}

pub fn part1(input: &str) -> String {
    let scales = parse_input(input);
    let mut ans = 0;
    for scale in scales {
        if scale.2 > scale.1 && scale.2 > scale.3 {
            ans += scale.0
        }
    }
    ans.to_string()
}

pub fn part2(input: &str) -> String {
    let scales = parse_input(input);
    let mut dark = 10000000;
    let mut shine = 0;
    let mut ans = 0;
    for scale in scales {
        if scale.4 > shine {
            shine = scale.4;
            if dark > scale.1 + scale.2 + scale.3 {
                dark = scale.1 + scale.2 + scale.3;
                ans = scale.0;
            }
        }
    }
    ans.to_string()
}

fn is_matte(scale: (i32, i32, i32, i32, i32)) -> bool {
    scale.4 <= 30
}

fn is_shiny(scale: (i32, i32, i32, i32, i32)) -> bool {
    scale.4 >= 33
}

fn is_red(scale: (i32, i32, i32, i32, i32)) -> bool {
    scale.1 > scale.2 && scale.1 > scale.3
}

fn is_green(scale: (i32, i32, i32, i32, i32)) -> bool {
    scale.2 > scale.1 && scale.2 > scale.3
}

fn is_blue(scale: (i32, i32, i32, i32, i32)) -> bool {
    scale.3 > scale.1 && scale.3 > scale.2
}

pub fn part3(input: &str) -> String {
    let scales = parse_input(input);
    let mut groups = HashMap::new();
    for scale in scales {
        let mut group_shine = "";
        if is_matte(scale) { group_shine = "matte" };
        if is_shiny(scale) { group_shine = "shiny" };
        let mut group_color = "";
        if is_red(scale) { group_color = "red" };
        if is_green(scale) { group_color = "green" };
        if is_blue(scale) { group_color = "blue" };
        groups.entry(format!("{}-{}", group_color, group_shine))
            .and_modify(|v: &mut Vec<i32>| v.push(scale.0))
            .or_insert(vec![scale.0]);
    }
    let mut group_size = 0;
    let mut ans = 0;
    for key in ["red-matte", "blue-matte", "green-matte", "red-shiny", "blue-shiny", "green-shiny"] {
        let group = groups.entry(key.to_owned()).or_insert(vec![]);
        if group_size < group.len() {
            ans = group.iter().sum();
            group_size = group.len();
        }
    }
    ans.to_string()
}
