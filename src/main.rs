use std::fs;

mod day1;

fn main() {
  let day1_input = fs::read_to_string("inputs/day1.txt").expect("failed to read inputs/day1.txt");
  let day1_ids: Vec<i32> = day1_input
    .lines()
    .map(|line| line.trim().parse().expect("invalid integer in inputs/day1.txt"))
    .collect();
  let day1_res = day1::product_of_three_most_common(day1_ids);
  println!("{day1_res}");
}
