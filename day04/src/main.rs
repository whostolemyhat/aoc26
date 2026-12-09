use std::{env::args, fs::read_to_string, io, ops::Rem};

fn main() -> Result<(), io::Error> {
  let args: Vec<String> = args().collect();

  let filename = &args[1];
  let input = read_to_string(filename)?;
  let part_1 = process_barcodes(&input);
  println!("part 1: {part_1}");

  let part_2 = process_part_2(&input);
  println!("part 2: {part_2}");

  Ok(())
}

fn find_size(word: &str, size: usize) -> bool {
  let mut substr: Vec<_> = word[0..size].chars().collect();

  for (index, c) in word.chars().enumerate() {
    let current = substr[index.rem(size)];

    match (current, c) {
      (_, '?') => continue,
      ('?', c) => substr[index.rem(size)] = c,
      (a, b) if a == b => continue,
      _ => return false,
    }
  }

  true
}

fn find_shortest(barcode: &str) -> usize {
  let mut result = 0;

  for i in 1..=barcode.len() {
    if find_size(barcode, i) {
      result = i;
      break;
    }
  }

  result
}

fn process_barcodes(input: &str) -> usize {
  let mut total = 0;
  input.lines().for_each(|l| {
    total += find_shortest(l.trim());
  });

  total
}

fn process_part_2(input: &str) -> usize {
  let mut merged = String::from(input);
  merged.retain(|c| !c.is_whitespace());
  process_barcodes(&merged)
}

#[cfg(test)]
mod test {
  use crate::{find_shortest, process_barcodes};

  #[test]
  fn it_should_total_barcodes() {
    let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    assert_eq!(process_barcodes(&input), 16);
  }

  #[test]
  fn it_should_find_shortest_seq() {
    assert_eq!(find_shortest(&"rgbrgbrgbr"), 3);
    assert_eq!(find_shortest(&"rvrvrv"), 2);
    assert_eq!(find_shortest(&"rrr"), 1);
    assert_eq!(find_shortest(&"rrv"), 3);
    assert_eq!(find_shortest(&"?rv"), 2);
    assert_eq!(find_shortest(&"r?b"), 3);
    assert_eq!(find_shortest(&"rrrrrrrb"), 8);
  }
}
