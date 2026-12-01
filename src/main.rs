use std::fs;

mod day1;

fn main() {
  let day1_input = fs::read_to_string("inputs/day1.txt").expect("failed to read inputs/day1.txt");
  let day1_ids: Vec<i32> = day1_input
    .lines()
    .map(|line| line.trim().parse().expect("invalid integer in inputs/day1.txt"))
    .collect();
  let day1_p1_res = day1::product_of_three_most_common(day1_ids.clone());
  let day1_p2_res = day1::product_of_three_least_common(day1_ids);
  
  println!("day 1 part 1: {day1_p1_res}");
  println!("day 1 part 2: {day1_p2_res}");
}
