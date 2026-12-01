use std::{collections::HashMap, env::args, fs::read_to_string, io};

fn main() -> Result<(), io::Error> {
  let args: Vec<String> = args().collect();

  let filename = &args[1];
  let input = read_to_string(filename)?;

  let total = calc(&input, &SortDirection::Descending);
  println!("part 2: {}", total);

  let part_2_total = calc(&input, &SortDirection::Ascending);
  println!("part 2: {}", part_2_total);

  Ok(())
}

enum SortDirection {
  Descending,
  Ascending,
}

type IdMap = Vec<(usize, usize)>;

fn parse_input(input: &str) -> IdMap {
  input
    .lines()
    .fold(HashMap::<usize, usize>::new(), |mut m, item| {
      let num = item
        .parse::<usize>()
        .expect(&format!("Failed to parse {}", item));

      *m.entry(num).or_default() += 1;

      m
    })
    .iter()
    .map(|(key, val)| (key.clone(), val.clone()))
    .collect()
}

fn sort_input<'a>(mapped: &'a mut IdMap, sort_direction: &SortDirection) -> &'a IdMap {
  match sort_direction {
    SortDirection::Ascending => mapped.sort_by(|a, b| a.1.cmp(&b.1)),
    _ => mapped.sort_by(|a, b| b.1.cmp(&a.1)),
  }
  mapped
}

fn calc(input: &str, sort_direction: &SortDirection) -> usize {
  let mut mapped = parse_input(&input);
  sort_input(&mut mapped, &sort_direction);

  let total = mapped.iter().take(3).fold(1, |acc, item| acc * item.0);

  total
}

#[cfg(test)]
mod test {
  use crate::{SortDirection, calc, parse_input, sort_input};

  #[test]
  fn it_should_parse_input() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    // hashmap iter is unstable
    // so sort for test comparison
    let mut parsed = parse_input(&input);
    parsed.sort_by(|a, b| a.1.cmp(&b.1));

    assert_eq!(
      parsed,
      vec![(55, 1), (45, 2), (78, 3), (76, 4), (43, 5), (57, 6)]
    );
  }

  #[test]
  fn it_should_sort_asc() {
    let mut input = vec![(45, 2), (76, 4), (55, 1), (57, 6), (78, 3), (43, 5)];
    assert_eq!(
      sort_input(&mut input, &SortDirection::Ascending),
      &vec![(55, 1), (45, 2), (78, 3), (76, 4), (43, 5), (57, 6)]
    );
  }

  #[test]
  fn it_should_sort_desc() {
    let mut input = vec![(45, 2), (76, 4), (55, 1), (57, 6), (78, 3), (43, 5)];
    assert_eq!(
      sort_input(&mut input, &SortDirection::Descending),
      &vec![(57, 6), (43, 5), (76, 4), (78, 3), (45, 2), (55, 1)]
    );
  }

  #[test]
  fn it_should_calc_total_desc() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    assert_eq!(calc(input, &SortDirection::Descending), 186276);
  }

  #[test]
  fn it_should_calc_total_asc() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    assert_eq!(calc(input, &SortDirection::Ascending), 193050);
  }
}
