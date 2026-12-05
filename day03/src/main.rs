use std::{collections::HashSet, env::args, fs::read_to_string, io};

fn main() -> Result<(), io::Error> {
  let args: Vec<String> = args().collect();

  let filename = &args[1];
  let input = read_to_string(filename)?;

  let grid = Grid::from(&input[..]);
  println!("part 1: {}", grid.find_squares(false));
  println!("part 2: {}", grid.find_squares(true));

  Ok(())
}

#[derive(Eq, PartialEq, Hash, Debug, Clone)]
struct Position {
  x: i32,
  y: i32,
}

fn sort_positions(a: &Position, b: &Position) -> std::cmp::Ordering {
  if a.y == b.y {
    a.x.partial_cmp(&b.x).expect("Failed to compare x vals")
  } else {
    a.y.partial_cmp(&b.y).expect("Failed to compare y vals")
  }
}

#[derive(PartialEq, Eq, Debug)]
struct Grid {
  width: i32,
  height: i32,
  corners: HashSet<Position>,
}

impl Grid {
  fn find_squares(&self, include_rotated: bool) -> usize {
    let mut total = 0;
    let mut found: HashSet<Vec<Position>> = HashSet::new();

    let mut corners: Vec<&Position> = self.corners.iter().collect();
    corners.sort_by(|a, b| sort_positions(a, b));

    if include_rotated {
      corners.iter().enumerate().for_each(|(index, position)| {
        let remaining_corners = &corners[index + 1..];

        for corner in remaining_corners {
          let matching_corners = find_corners(position, corner);
          // no dupes
          let mut search_corners = vec![
            Position {
              ..matching_corners.0
            },
            Position {
              ..matching_corners.1
            },
            Position { ..**position },
            Position { ..**corner },
          ];

          search_corners.sort_by(|a, b| sort_positions(a, b));

          let diag1 = diag(&search_corners[0], &search_corners[3]);
          let diag2 = diag(&search_corners[1], &search_corners[2]);

          if HashSet::from([&matching_corners.0, &matching_corners.1, position, corner]).len() == 4
            && !found.contains(&search_corners)
            && self.corners.contains(&matching_corners.0)
            && self.corners.contains(&matching_corners.1)
            && i32::abs(diag1.0) + i32::abs(diag1.1) == i32::abs(diag2.0) + i32::abs(diag2.1)
          {
            total += 1;
            found.insert(search_corners);
          }
        }
      });
    } else {
      let mut search_size = 1;
      loop {
        for y in 0..self.height {
          for x in 0..self.width {
            if self.corners.contains(&Position { x, y }) {
              // found top left
              // top right
              if self.corners.contains(&Position { x: x + search_size, y}) &&
            // bottom left
            self.corners.contains(&Position { x,y: y + search_size }) &&
            // bottom right
            self.corners.contains(&Position { x: x + search_size, y: y+ search_size })
              {
                total += 1;
              }
            }
          }
        }

        search_size += 1;
        if search_size > self.width {
          break;
        }
      }
    }

    total
  }
}
impl From<&str> for Grid {
  fn from(value: &str) -> Self {
    let mut height = 0;
    let mut corners = HashSet::new();

    let map: Vec<char> = value
      .lines()
      .flat_map(|line| {
        let row = line.trim().chars().collect::<Vec<_>>();
        row.iter().enumerate().for_each(|(index, item)| {
          if *item == '#' {
            corners.insert(Position {
              x: index as i32,
              y: height,
            });
          }
        });
        height += 1;
        row
      })
      .collect();

    let width = map.len() as i32 / height;

    Self {
      height,
      width,
      corners,
    }
  }
}

/// takes pair of corners and returns co-ords for remaining pair
fn find_corners(a: &Position, b: &Position) -> (Position, Position) {
  // diff coords
  let diff = (i32::abs(b.x - a.x), b.y - a.y);

  // flip coords
  // add to each of pair
  (
    Position {
      x: a.x - diff.1,
      y: a.y + diff.0,
    },
    Position {
      x: b.x - diff.1,
      y: b.y + diff.0,
    },
  )
}

fn diag(a: &Position, b: &Position) -> (i32, i32) {
  (b.x - a.x, b.y - a.y)
}

#[cfg(test)]
mod test {
  use std::collections::HashSet;

  use crate::{Grid, Position, find_corners};

  #[test]
  fn it_should_find_corners_from_pair() {
    assert_eq!(
      // 3, 1
      // -1, 3
      // -1, 3
      find_corners(&Position { x: 1, y: 0 }, &Position { x: 4, y: 1 }),
      (Position { x: 0, y: 3 }, Position { x: 3, y: 4 })
    );

    assert_eq!(
      // -4, 0
      // 0, 4
      // 0, 4
      find_corners(&Position { x: 0, y: 0 }, &Position { x: 4, y: 0 }),
      (Position { x: 0, y: 4 }, Position { x: 4, y: 4 })
    );
    assert_eq!(
      // 2, 2
      // 2, 2
      // 2, 2
      find_corners(&Position { x: 2, y: 0 }, &Position { x: 4, y: 2 }),
      (Position { x: 0, y: 2 }, Position { x: 2, y: 4 })
    );
    assert_eq!(
      // -4, 2
      // 2, 4
      // 2, 4
      find_corners(&Position { x: 4, y: 0 }, &Position { x: 6, y: 4 }),
      (Position { x: 0, y: 2 }, Position { x: 2, y: 6 })
    );
  }

  #[test]
  fn grid_should_parse() {
    let input = "#...#
.....
.....
.....
#...#";
    let grid = Grid::from(input);
    assert_eq!(
      grid,
      Grid {
        width: 5,
        height: 5,
        corners: HashSet::from([
          Position { x: 0, y: 4 },
          Position { x: 0, y: 1 },
          Position { x: 4, y: 1 },
          Position { x: 4, y: 4 }
        ])
      }
    )
  }

  #[test]
  fn it_should_find_single_squares() {
    let input = "#...#
    .....
    .....
    .....
    #...#";
    let mut grid = Grid::from(input);

    assert_eq!(grid.find_squares(false), 1);

    let second = ".#..#
    .....
    .....
    .#..#
    .....";
    grid = Grid::from(second);
    assert_eq!(grid.find_squares(false), 1);

    let third = ".....
    .....
    .##..
    .##..
    .....";
    grid = Grid::from(third);
    assert_eq!(grid.find_squares(false), 1);

    let fourth = "#.###
    .##.#
    ##.##
    .#.#.
    .##.#
    ";
    grid = Grid::from(fourth);
    assert_eq!(grid.find_squares(false), 1);
  }

  #[test]
  fn it_should_find_two_squares() {
    let first = "#..#
.##.
.##.
#..#";
    let grid = Grid::from(first);
    assert_eq!(grid.find_squares(false), 2);
  }

  #[test]
  fn it_should_find_many_squares() {
    let first = "#.#.#
.....
#.#.#
.....
#.#.#";
    let mut grid = Grid::from(first);
    assert_eq!(grid.find_squares(false), 5);

    let second = "#####
#####
#####
#####
#####";
    grid = Grid::from(second);
    assert_eq!(grid.find_squares(false), 30);
  }

  #[test]
  fn it_should_count_rotated_squares() {
    let first = "#...#
        .....
        .....
        .....
        #...#";
    let grid = Grid::from(first);
    assert_eq!(grid.find_squares(true), 1);
    let second = ".#...
        ....#
        .....
        #....
        ...#.";

    let second_grid = Grid::from(second);
    assert_eq!(second_grid.find_squares(true), 1);

    let third = "..#..
    .....
    #...#
    .....
    ..#..";
    // 2,0  0,2  4,2  2,4
    let third_grid = Grid::from(third);
    assert_eq!(third_grid.find_squares(true), 1);

    let fourth = "....#..
    .......
    #......
    .......
    ......#
    .......
    ..#....";

    let fourth_grid = Grid::from(fourth);
    assert_eq!(fourth_grid.find_squares(true), 1);
  }

  #[test]
  fn it_should_count_multiple_rotated_squares() {
    let first = "#..#..#
    .......
    .......
    #..#..#
    .......
    .......
    #..#..#";
    let mut grid = Grid::from(first);
    assert_eq!(grid.find_squares(true), 6);

    let second = "..#....
    ....#..
    .#....#
    ...#...
    #....#.
    ..#....
    ....#..
    ";

    grid = Grid::from(second);
    assert_eq!(grid.find_squares(true), 6);

    let third = "#.###
    .##.#
    ##.##
    .#.#.
    .##.#";
    let mut grid = Grid::from(third);
    assert_eq!(grid.find_squares(true), 5);

    let fourth = "#######
    #######
    #######
    #######
    #######
    #######
    #######";
    grid = Grid::from(fourth);
    assert_eq!(grid.find_squares(true), 196);
  }
}
