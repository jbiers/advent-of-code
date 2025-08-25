use std::{fs::read_to_string};

fn main() {
    let mut first_list: Vec<i32> = Vec::new();
    let mut second_list: Vec<i32> = Vec::new();

    let mut dist_list: Vec<i32> = Vec::new();

    if let Ok(contents) = read_to_string("input.txt") {
        for line in contents.lines() {
            let line_values: Vec<&str> = line.split("   ").collect();

            first_list.push(line_values[0].parse::<i32>().unwrap());
            second_list.push(line_values[1].parse::<i32>().unwrap());
        }
    } else {
        eprintln!("File not found or could not be read.");
    }

    first_list.sort();
    second_list.sort();

    let mut dist: i32;
    for (index, item) in first_list.iter().enumerate() {
        dist = (*item - second_list[index]).abs();
        dist_list.push(dist);
        println!("{}", dist_list[index])
    }

    let total_sum: i32 = dist_list.iter().sum();
    println!("Total distance: {}", total_sum)
}
