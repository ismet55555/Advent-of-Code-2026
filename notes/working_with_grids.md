# Working with Grids: A Short Guide

## Overview

Grids show up in almost every Advent of Code year: mazes, maps, falling
rocks, robots that walk and turn. The puzzle changes, but the building
blocks are always the same.

Picking the right storage is most of the work:

| Need | Use |
| --- | --- |
| Every cell matters, fixed size | `Vec<Vec<char>>` (or `Vec<Vec<u8>>`) |
| Only a few cells matter (walls, trees) | `HashSet<(usize, usize)>` |
| Only some cells, each with a value | `HashMap<(usize, usize), T>` |
| Grid grows or goes negative | `HashSet<(i64, i64)>` |
| One flat buffer, simple indexing | `Vec<T>` with `row * width + col` |

## Setup

No crate is needed. Pick one convention and stick with it everywhere:

- Coordinates are `(row, col)`, **not** `(x, y)`.
- `row` grows **down**, `col` grows **right**.
- `grid[row][col]`: the outer `Vec` is rows, so row comes first.

```rust
use std::collections::{HashMap, HashSet, VecDeque};
```

> Snippets assume `edition = "2021"` (the cargo default). In older editions,
> `array.into_iter()` gives references instead of values.

## Examples

Each example is a pattern.

### 1. Parsing the input

```rust
// The everyday parse: one Vec<char> per line.
let grid: Vec<Vec<char>> = input_raw
    .lines()
    .map(|line| line.chars().collect())
    .collect();
let height = grid.len();
let width = grid[0].len();

// Bytes instead of chars. Compare with b'#' instead of '#'.
let bytes: Vec<Vec<u8>> = input_raw
    .lines()
    .map(|line| line.bytes().collect())
    .collect();

// A grid of digits, like "12345".
let digits: Vec<Vec<u32>> = input_raw
    .lines()
    .map(|line| line.chars().map(|ch| ch.to_digit(10).unwrap()).collect())
    .collect();
```

### 2. Finding special cells

```rust
// Find the one 'S' on the map.
// find_map stops at the first row where position() finds a match.
let start: (usize, usize) = grid
    .iter()
    .enumerate()
    .find_map(|(row, line)| line.iter().position(|&ch| ch == 'S').map(|col| (row, col)))
    .unwrap();

// Collect every '#' into a set. Good when walls or trees are all you care about.
let walls: HashSet<(usize, usize)> = grid
    .iter()
    .enumerate()
    .flat_map(|(row, line)| line.iter().enumerate().map(move |(col, &ch)| ((row, col), ch)))
    .filter(|&(_, ch)| ch == '#')
    .map(|(pos, _)| pos)
    .collect();
```

### 3. Same grid, three views

You can build all three views in one pass. Usually you only need one, so
pick the view that matches how you will look things up.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    row: usize,
    col: usize,
    val: char,
}

let mut points: Vec<Point> = Vec::new();
let mut cells: HashMap<(usize, usize), char> = HashMap::new();

for (row, line) in grid.iter().enumerate() {
    for (col, &val) in line.iter().enumerate() {
        points.push(Point { row, col, val });
        cells.insert((row, col), val);
    }
}
```

- `grid[row][col]`: fast, but panics outside the grid.
- `for p in &points {}`: easy to filter, for example "every tree".
- `cells.get(&(row, col))`: returns `None` outside the grid, with no panic.

### 4. Directions

```rust
// Order matters: clockwise starting from up.
// Then (i + 1) % 4 turns right and (i + 3) % 4 turns left.
const DIRS4: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

// Include diagonals when the puzzle says "adjacent including diagonally".
const DIRS8: [(isize, isize); 8] = [
    (-1, -1), (-1, 0), (-1, 1),
    ( 0, -1),          ( 0, 1),
    ( 1, -1), ( 1, 0), ( 1, 1),
];

// Turning without an index, given a step (dr, dc):
let right = (dc, -dr); // (-1, 0) up -> (0, 1) right
let left = (-dc, dr);  // (-1, 0) up -> (0, -1) left
```

When a direction has to be stored, matched, or parsed from `^ > v <`, an
`enum` reads better than a tuple:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    fn delta(self) -> (isize, isize) {
        match self {
            Dir::Up => (-1, 0),
            Dir::Right => (0, 1),
            Dir::Down => (1, 0),
            Dir::Left => (0, -1),
        }
    }

    fn turn_right(self) -> Dir {
        match self {
            Dir::Up => Dir::Right,
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
        }
    }

    fn from_char(ch: char) -> Option<Dir> {
        match ch {
            '^' => Some(Dir::Up),
            '>' => Some(Dir::Right),
            'v' => Some(Dir::Down),
            '<' => Some(Dir::Left),
            _ => None,
        }
    }
}
```

### 5. Stepping safely and finding neighbors

`usize` cannot go below zero, so `row - 1` at row 0 panics in debug builds.
`checked_add_signed` returns `None` instead, which `?` passes along.

```rust
/// One step in a direction. None if it leaves the grid.
fn step(
    row: usize,
    col: usize,
    (dr, dc): (isize, isize),
    height: usize,
    width: usize,
) -> Option<(usize, usize)> {
    let next_row = row.checked_add_signed(dr)?; // None if it goes below 0
    let next_col = col.checked_add_signed(dc)?;
    if next_row < height && next_col < width {
        Some((next_row, next_col))
    } else {
        None
    }
}

/// All in-bounds neighbors, up/right/down/left.
fn neighbors4(
    row: usize,
    col: usize,
    height: usize,
    width: usize,
) -> impl Iterator<Item = (usize, usize)> {
    DIRS4
        .into_iter()
        .filter_map(move |dir| step(row, col, dir, height, width))
}

// Panic-free lookup, without a helper:
let cell: Option<&char> = grid.get(row).and_then(|line| line.get(col));
```

### 6. Flood fill (finding a region)

This is BFS from the collections guide, using `neighbors4`. It marks every
connected cell with the same value.

```rust
let target = grid[start.0][start.1];
let mut region: HashSet<(usize, usize)> = HashSet::new();
let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

region.insert(start);
queue.push_back(start);

while let Some((row, col)) = queue.pop_front() {
    for (next_row, next_col) in neighbors4(row, col, height, width) {
        // insert() is the visited check, as in the collections guide.
        if grid[next_row][next_col] == target && region.insert((next_row, next_col)) {
            queue.push_back((next_row, next_col));
        }
    }
}
```

### 7. Printing the grid for debugging

```rust
fn print_grid(grid: &[Vec<char>]) {
    for line in grid {
        println!("{}", line.iter().collect::<String>());
    }
}

// Sparse grid in a HashSet<(i64, i64)>: work out the bounds, then draw.
let min_row = positions.iter().map(|p| p.0).min().unwrap();
let max_row = positions.iter().map(|p| p.0).max().unwrap();
let min_col = positions.iter().map(|p| p.1).min().unwrap();
let max_col = positions.iter().map(|p| p.1).max().unwrap();

for row in min_row..=max_row {
    let line: String = (min_col..=max_col)
        .map(|col| if positions.contains(&(row, col)) { '#' } else { '.' })
        .collect();
    println!("{line}");
}
```

### 8. Transpose and rotate

Handy when a puzzle says "tilt north, then west", or when checking columns
is easier as rows.

```rust
/// Rows become columns.
fn transpose(grid: &[Vec<char>]) -> Vec<Vec<char>> {
    let (height, width) = (grid.len(), grid[0].len());
    (0..width)
        .map(|col| (0..height).map(|row| grid[row][col]).collect())
        .collect()
}

/// Rotate 90 degrees clockwise. Each new row is an old column read bottom to top.
fn rotate_right(grid: &[Vec<char>]) -> Vec<Vec<char>> {
    let (height, width) = (grid.len(), grid[0].len());
    (0..width)
        .map(|col| (0..height).rev().map(|row| grid[row][col]).collect())
        .collect()
}
```

### 9. Distance and wrapping

```rust
// Manhattan distance: steps when you can only move up/down/left/right.
let distance = a.0.abs_diff(b.0) + a.1.abs_diff(b.1); // works on usize

// Wrap-around edges (walk off the right, come back on the left).
// rem_euclid always returns a positive result, unlike %.
let wrapped_row = (row - 1).rem_euclid(height as i32); // -1 becomes height - 1
let wrapped_col = (col + 5).rem_euclid(width as i32);
```

## Tips

Choose one convention, stay in bounds, and print often.

- **Always `(row, col)`.** Mixing in `(x, y)` is the most common grid bug.
  If a puzzle gives `x, y`, convert once while parsing.
- **`usize` or `i32`?** Use `usize` for fixed grids, stepping with
  `checked_add_signed`. Use `i32` or `i64` when positions can go negative
  (infinite or growing grids), and cast only when indexing.
- **Never trust `row - 1`.** At the edge it underflows. Use `step`,
  `checked_sub`, or `grid.get()`.
- **Store sparse grids sparsely.** If most cells are `.`, a
  `HashSet` of the interesting cells is smaller and easier to change.
- **Pad the grid to skip bounds checks.** Add a border of `.` around the
  input and the real cells always have neighbors. Remember the offset.
- **Find the start, then overwrite it.** After finding `S`, set that cell to
  `.` so the rest of your code treats it like normal ground.
- **Build a new grid for "all at once" updates.** If every cell changes
  based on its neighbors, read from the old grid and write to a clone.
  Editing in place mixes old and new values.
- **Repeat a billion times? Look for a cycle.** Store each grid state in a
  `HashMap<Vec<Vec<char>>, usize>` with the step it appeared at. Once a state
  repeats, the rest is arithmetic.
- **State includes direction.** For "has the guard been here before?",
  store `(row, col, dir)`, not just `(row, col)`.
- **Check the real input's shape.** Inputs often have a trailing newline or
  are not square. Use `lines()`, and never assume `height == width`.
- **Print small examples.** `print_grid` after each step catches most bugs
  faster than reading code.

## Cheat sheet

### Parsing

| Snippet | What it does |
| --- | --- |
| `input.lines().map(\|l\| l.chars().collect()).collect()` | `Vec<Vec<char>>` |
| `line.bytes()` | Bytes, compare with `b'#'` |
| `ch.to_digit(10)` | `'7'` to `Some(7)` |
| `grid.len()`, `grid[0].len()` | Height, width |
| `line.iter().position(\|&c\| c == 'S')` | Column of the first match in a row |
| `input.split("\n\n")` | Split input into blocks, such as a map and moves |

### Moving around

| Snippet | What it does |
| --- | --- |
| `DIRS4[(i + 1) % 4]` | Turn right (clockwise list) |
| `DIRS4[(i + 3) % 4]` | Turn left |
| `(dc, -dr)` | Turn a step right |
| `(-dc, dr)` | Turn a step left |
| `(-dr, -dc)` | Turn around |
| `row.checked_add_signed(dr)` | Step on `usize`, `None` below zero |
| `grid.get(r).and_then(\|l\| l.get(c))` | Lookup with no panic |
| `x.rem_euclid(n)` | Wrap around edges, never negative |
| `a.abs_diff(b)` | Distance between two `usize` values |

### Direction deltas

| Name | `(dr, dc)` | Char |
| --- | --- | --- |
| Up / North | `(-1, 0)` | `^` |
| Right / East | `(0, 1)` | `>` |
| Down / South | `(1, 0)` | `v` |
| Left / West | `(0, -1)` | `<` |

### Flat grid

| Snippet | What it does |
| --- | --- |
| `row * width + col` | `(row, col)` to index |
| `(index / width, index % width)` | Index to `(row, col)` |
| `input.lines().flat_map(\|l\| l.chars()).collect()` | One flat `Vec<char>` |

### Quick examples

```rust
let height = grid.len();
let width = grid[0].len();
let in_bounds = row < height && col < width;          // usize
let in_bounds_i = r >= 0 && c >= 0 && (r as usize) < height && (c as usize) < width; // i32
let tree_count = grid.iter().flatten().filter(|&&ch| ch == '#').count();
let column: Vec<char> = grid.iter().map(|line| line[col]).collect();
let row_text: String = grid[row].iter().collect();
```
