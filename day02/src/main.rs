use std::{env::args, fs::read_to_string, io};

fn main() -> Result<(), io::Error> {
  let args: Vec<String> = args().collect();

  let filename = &args[1];
  let input = read_to_string(filename)?;

  let total = run_programme(&input.trim());
  println!("part 1: {total}");

  let part_2_total = sort_and_run(&input.trim());
  println!("part 2: {part_2_total}");

  Ok(())
}

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn run_programme(programme: &str) -> usize {
  // how far through the programme
  let mut robot_pos = 0;
  // steps taken
  let mut total = 0;
  // current point in order
  let mut cursor: usize = 0;
  let instructions: Vec<char> = programme.chars().collect();

  loop {
    // don't check current pos
    total += 1;
    cursor = (cursor + 1).rem_euclid(ORDER.len());

    let current = ORDER[cursor];
    let target = instructions[robot_pos];

    if current == target {
      robot_pos += 1;
      if robot_pos >= instructions.len() {
        break;
      }
    }
  }

  total
}

fn distance_sort(programme: &str) -> String {
  let mut sorted = programme.chars().collect::<Vec<char>>();
  sorted.sort_by(|a, b| {
    if a == b {
      return std::cmp::Ordering::Equal;
    }
    if get_distance(a) > get_distance(b) {
      return std::cmp::Ordering::Less;
    }
    return std::cmp::Ordering::Greater;
  });

  let output_str = sorted.iter().collect();
  output_str
}

fn get_distance(current: &char) -> usize {
  // wrap around backwards
  ((ORDER.len()
    + (ORDER
      .iter()
      .position(|c| c == current)
      .expect("failed to find char {current}"))
    - 1)
    .rem_euclid(ORDER.len()))
  .rem_euclid(ORDER.len())
}

fn sort_and_run(programme: &str) -> usize {
  let sorted = distance_sort(&programme);
  run_programme(&sorted)
}

#[cfg(test)]
mod test {
  use crate::{distance_sort, run_programme, sort_and_run};

  #[test]
  fn it_should_run_programme_from_start() {
    assert_eq!(run_programme(&"o"), 1);
    assert_eq!(run_programme(&"b"), 4);
    assert_eq!(run_programme(&"ob"), 4);
    assert_eq!(run_programme(&"obb"), 10);
    assert_eq!(run_programme(&"obbv"), 11);
    assert_eq!(run_programme(&"obbvb"), 16);

    assert_eq!(run_programme(&"roygbv"), 11);
    assert_eq!(run_programme(&"vbgyor"), 30);
    assert_eq!(run_programme(&"vvvvvv"), 35);
  }

  #[test]
  fn it_should_distance_sort() {
    assert_eq!(distance_sort(&"rybryb"), "rrbbyy");
    assert_eq!(distance_sort(&"vrvbvg"), "rvvvbg");
  }

  #[test]
  fn it_should_calc_part_2() {
    assert_eq!(sort_and_run(&"rybryb"), 32);
    assert_eq!(sort_and_run(&"vrvbvg"), 33);
    assert_eq!(sort_and_run(&"groovyyoyo"), 55);
    assert_eq!(sort_and_run(&"roygbvroygbvroygbv"), 103);
  }
}
