# Iterators: A Short Guide

## Overview

An iterator hands out items one at a time. Most puzzle code is a chain of
iterator calls: split the input, transform each piece, then combine the
results.

There are two kinds of methods:

| Kind | What it does | Examples |
| --- | --- | --- |
| Adapter | Turns one iterator into another. Lazy: nothing runs yet | `map`, `filter`, `zip`, `enumerate` |
| Consumer | Pulls every item through and returns a final value | `sum`, `count`, `collect`, `max` |

An adapter chain does no work until a consumer pulls items through it.

Use iterator chains when:

- you transform or filter a list into a new list
- you reduce a list to one number (total, count, best)
- you parse lines of text into structured data
- you compare items with their neighbors or with a second list

A plain `for` loop is better when the loop body has many steps, changes
outside state, or needs to `break` or `return` early from the function.

## Setup

Everything here is in the standard library, so you need no imports. The
`Iterator` trait is always in scope.

Where the iterator comes from controls what it yields:

| Call | Yields | Original after |
| --- | --- | --- |
| `v.iter()` | `&T` (references) | Still usable |
| `v.iter_mut()` | `&mut T` (editable references) | Still usable, maybe changed |
| `v.into_iter()` | `T` (owned values) | Moved, no longer usable |
| `for x in &v` | Same as `v.iter()` | Still usable |
| `for x in v` | Same as `v.into_iter()` | Moved |

Text has its own sources:

```rust
let text = "a b c\nd e f";

text.lines();            // "a b c", "d e f"
text.split('\n');        // Same as lines(), but keeps a trailing ""
text.split_whitespace(); // "a", "b", "c", "d", "e", "f"
text.split(", ");        // Split on an exact string
text.chars();            // Each char
text.bytes();            // Each u8, faster for plain ASCII
```

## Examples

Each example is a pattern.

### 1. Parse lines into numbers

```rust
let text = "10\n20\n30";

// parse() returns Result, so unwrap() each one.
// The type on the left tells collect() what to build.
let nums: Vec<i64> = text
    .lines()
    .map(|line| line.parse().unwrap())
    .collect();

// Several numbers per line, separated by spaces.
let rows: Vec<Vec<i64>> = "1 2 3\n4 5 6"
    .lines()
    .map(|line| {
        line.split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect()
    })
    .collect();
```

### 2. Reduce to one value

```rust
let nums = vec![3, 8, 1, 9, 4];

let total: i32 = nums.iter().sum();          // 25
let product: i32 = nums.iter().product();    // 864
let evens = nums.iter().filter(|n| *n % 2 == 0).count(); // 2

// max and min return Option, because the list could be empty.
let biggest = nums.iter().max();             // Some(&9)

// fold carries a running value. Here: the running total of squares.
let squares = nums.iter().fold(0, |acc, n| acc + n * n);
```

`sum` and `product` often need a type annotation, either on the variable
(`let total: i32`) or on the call (`.sum::<i32>()`).

### 3. Find the best item by a key

```rust
let words = vec!["pear", "fig", "banana"];

// Compares by the value the closure returns, but returns the item.
let longest = words.iter().max_by_key(|w| w.len());  // Some(&"banana")
let shortest = words.iter().min_by_key(|w| w.len()); // Some(&"fig")

// Floats do not implement Ord, so use max_by with partial_cmp.
let scores = vec![1.5, 3.2, 2.7];
let best = scores
    .iter()
    .max_by(|a, b| a.partial_cmp(b).unwrap()); // Some(&3.2)
```

If two items tie, `max_by_key` returns the last one and `min_by_key`
returns the first one.

### 4. Search and test

```rust
let nums = vec![4, 7, 10, 13];

let first_odd = nums.iter().find(|n| *n % 2 == 1);        // Some(&7)
let where_ten = nums.iter().position(|n| *n == 10);       // Some(2)
let any_big = nums.iter().any(|n| *n > 12);               // true
let all_pos = nums.iter().all(|n| *n > 0);                // true

// find_map: transform and find in one step.
// Returns the first Some the closure produces.
let first_number = ["x", "y", "42", "7"]
    .iter()
    .find_map(|s| s.parse::<i32>().ok());                 // Some(42)
```

`find`, `position`, `any` and `all` stop at the first answer instead of
reading the rest.

### 5. Track the index

```rust
let letters = vec!['a', 'b', 'c'];

// enumerate pairs each item with its index, starting at 0.
for (i, ch) in letters.iter().enumerate() {
    println!("{i}: {ch}");
}

// Grid coordinates: one enumerate for rows, one for columns.
let grid = "ab\ncd";
for (row, line) in grid.lines().enumerate() {
    for (col, ch) in line.chars().enumerate() {
        println!("({row}, {col}) = {ch}");
    }
}
```

### 6. Neighbors and fixed-size groups

These are slice methods, so call them on a `Vec` or slice, not on an
iterator.

```rust
let nums = vec![1, 3, 6, 10];

// windows(n): every run of n items next to each other, overlapping.
// [1, 3], [3, 6], [6, 10]
let gaps: Vec<i32> = nums.windows(2).map(|w| w[1] - w[0]).collect();
// gaps = [2, 3, 4]

// chunks(n): split into groups of n, no overlap.
// The last group can be shorter.
// [1, 3], [6, 10]
for pair in nums.chunks(2) {
    println!("{pair:?}");
}
```

### 7. Walk two lists side by side

```rust
let names = vec!["a", "b", "c"];
let ages = vec![30, 25, 40];

// zip stops at the shorter list.
for (name, age) in names.iter().zip(ages.iter()) {
    println!("{name} is {age}");
}

// Comparing two lists item by item.
let left = vec![1, 2, 3];
let right = vec![1, 5, 3];
let differences = left.iter().zip(&right).filter(|(a, b)| a != b).count(); // 1
```

### 8. Filter and transform together

```rust
let raw = vec!["5", "", "x", "12"];

// filter_map keeps only the Some values.
// Here it drops anything that fails to parse.
let nums: Vec<i32> = raw.iter().filter_map(|s| s.parse().ok()).collect();
// nums = [5, 12]

// flat_map turns each item into many items, then joins them.
let lines = vec!["a b", "c d e"];
let words: Vec<&str> = lines.iter().flat_map(|l| l.split(' ')).collect();
// words = ["a", "b", "c", "d", "e"]

// flatten does the same for something that is already nested.
let nested = vec![vec![1, 2], vec![3]];
let flat: Vec<i32> = nested.into_iter().flatten().collect(); // [1, 2, 3]
```

### 9. Take or skip by a condition

```rust
let nums = vec![1, 2, 3, 10, 4, 5];

// Stop at the first item that fails the test.
let start: Vec<_> = nums.iter().take_while(|n| **n < 5).collect(); // [1, 2, 3]

// Skip until the first item that fails the test, then keep the rest.
let rest: Vec<_> = nums.iter().skip_while(|n| **n < 5).collect(); // [10, 4, 5]

// Fixed counts.
let first_two: Vec<_> = nums.iter().take(2).collect(); // [1, 2]
let after_two: Vec<_> = nums.iter().skip(2).collect(); // [3, 10, 4, 5]
```

### 10. Input split into blocks

Many inputs separate sections with a blank line.

```rust
let text = "1\n2\n\n3\n4\n5";

// Splitting on "\n\n" gives one string per block.
// Note: Windows line endings are "\r\n", so a file saved on Windows
// splits on "\r\n\r\n" instead.
let block_sums: Vec<i32> = text
    .split("\n\n")
    .map(|block| block.lines().map(|l| l.parse::<i32>().unwrap()).sum())
    .collect();
// block_sums = [3, 12]

// Two sections, such as rules then data.
let (top, bottom) = "a\nb\n\nc".split_once("\n\n").unwrap();
```

### 11. Collect into other types

`collect` builds whatever type you ask for.

```rust
use std::collections::{HashMap, HashSet};

let words = vec!["hi", "yo", "hi"];

let unique: HashSet<&str> = words.iter().copied().collect();
let lengths: HashMap<&str, usize> = words.iter().map(|w| (*w, w.len())).collect();
let joined: String = vec!['a', 'b', 'c'].into_iter().collect(); // "abc"

// Collecting Results: Ok(Vec) if every item worked,
// otherwise the first Err.
let parsed: Result<Vec<i32>, _> = ["1", "2", "x"].iter().map(|s| s.parse::<i32>()).collect();
// parsed is Err, because "x" is not a number

// Same idea with Option.
let all_some: Option<Vec<i32>> = vec![Some(1), Some(2)].into_iter().collect(); // Some([1, 2])

// Split into two lists by a test.
let (even, odd): (Vec<i32>, Vec<i32>) = (1..=6).partition(|n| n % 2 == 0);

// Split a list of pairs into two lists.
let (xs, ys): (Vec<i32>, Vec<i32>) = vec![(1, 'a'), (2, 'b')]
    .into_iter()
    .map(|(n, c)| (n, c as i32))
    .unzip();
```

### 12. Ranges, steps and reverse

```rust
for i in 0..5 {}        // 0, 1, 2, 3, 4
for i in 0..=5 {}       // 0, 1, 2, 3, 4, 5
for i in (0..5).rev() {}          // 4, 3, 2, 1, 0
for i in (0..10).step_by(3) {}    // 0, 3, 6, 9

// Repeat a pattern forever, then take what you need.
let cycled: Vec<_> = [1, 2, 3].iter().cycle().take(7).collect();
// [1, 2, 3, 1, 2, 3, 1]
```

### 13. Running state with `scan`

`scan` is `fold` that also yields every in-between value.

```rust
let changes = vec![5, -2, 4, -10];

// Yields the running total after each step.
let totals: Vec<i32> = changes
    .iter()
    .scan(0, |total, c| {
        *total += c;
        Some(*total)
    })
    .collect();
// totals = [5, 3, 7, -3]
```

### 14. Look ahead with `peekable`

```rust
let mut chars = "aaabcc".chars().peekable();

// peek() shows the next item without taking it.
// Useful for grouping runs of the same value.
while let Some(c) = chars.next() {
    let mut run = 1;
    while chars.peek() == Some(&c) {
        chars.next();
        run += 1;
    }
    println!("{c} x{run}");
}
// a x3, b x1, c x2
```

## Tips

- **Nothing happens without a consumer.** A chain ending in `map` or
  `filter` does no work. The compiler warns with "unused `Map` that must be
  used".
- **Know what you are holding.** `iter()` gives `&T`, and `filter` adds one
  more `&`, which is why you see `|n| **n > 5`. Call `.copied()` (or
  `.cloned()` for non-`Copy` types) early to work with plain values.
- **Annotate `collect`, `sum` and `parse`.** Each one needs to know the
  output type. Put it on the variable or use turbofish (`::<T>`).
- **Iterators are single-use.** After a consumer runs, the iterator is
  spent. Collect into a `Vec` if you need to go over the items twice.
- **Watch the trailing newline.** Input files usually end with `\n`.
  `lines()` handles it, but `split('\n')` yields an empty last string that
  makes `parse().unwrap()` panic.
- **Trim before parsing.** `"42\n".parse::<i32>()` fails. Call `.trim()`
  first when you are unsure.
- **`windows` and `chunks` live on slices.** Collect into a `Vec` first if
  you only have an iterator. itertools' `tuple_windows` works on any
  iterator.
- **`max_by_key` keeps the last tie.** If you need the first one, reverse
  the list first or use `min_by_key` with a negated key.
- **Do not `collect` in the middle for no reason.** Every `collect` builds a
  new allocation. Chain the adapters straight through when you can.
- **Switch to a `for` loop when the closure gets long.** If the chain is
  hard to read, a loop is often clearer and runs just as fast.

## Cheat sheet

### Consumers (end the chain)

| Method | Returns | What it does |
| --- | --- | --- |
| `collect()` | Any collection | Builds a `Vec`, `HashMap`, `String`, `Result<Vec>` and so on |
| `sum()`, `product()` | Number | Adds or multiplies all items |
| `count()` | `usize` | Number of items |
| `min()`, `max()` | `Option<T>` | Smallest or largest item |
| `min_by_key(f)`, `max_by_key(f)` | `Option<T>` | Best item by a computed key |
| `min_by(f)`, `max_by(f)` | `Option<T>` | Best item by a custom compare (floats) |
| `fold(init, f)` | Any | Running value through every item |
| `reduce(f)` | `Option<T>` | `fold` that uses the first item as the start |
| `any(f)`, `all(f)` | `bool` | Does any item, or every item, pass |
| `find(f)` | `Option<T>` | First item that passes |
| `find_map(f)` | `Option<U>` | First `Some` produced by `f` |
| `position(f)` | `Option<usize>` | Index of the first item that passes |
| `last()` | `Option<T>` | Final item |
| `nth(n)` | `Option<T>` | Item at index `n`, consuming up to it |
| `partition(f)` | `(C, C)` | Two collections: passed and failed |
| `unzip()` | `(C, C)` | Splits pairs into two collections |
| `for_each(f)` | `()` | Runs `f` on every item |

### Adapters (lazy, chainable)

| Method | What it does |
| --- | --- |
| `map(f)` | Transforms each item |
| `filter(f)` | Keeps items that pass |
| `filter_map(f)` | Transforms and keeps only `Some` results |
| `flat_map(f)` | Turns each item into many, then joins them |
| `flatten()` | Joins nested iterators or drops `None` |
| `enumerate()` | Pairs each item with its index |
| `zip(other)` | Pairs items from two iterators |
| `chain(other)` | One iterator after the other |
| `take(n)`, `skip(n)` | First `n` items, or all but the first `n` |
| `take_while(f)`, `skip_while(f)` | Same, by a test instead of a count |
| `step_by(n)` | Every `n`th item |
| `rev()` | Reverse order (needs a double-ended iterator) |
| `cycle()` | Repeats forever |
| `scan(init, f)` | Running state, yields each step |
| `peekable()` | Adds `peek()` to look ahead |
| `copied()`, `cloned()` | Turns `&T` into `T` |
| `inspect(f)` | Runs `f` on each item without changing it (debugging) |

### Slice methods (on `Vec` and `&[T]`)

| Method | What it does |
| --- | --- |
| `windows(n)` | Overlapping runs of `n` items |
| `chunks(n)` | Non-overlapping groups of `n` items |
| `iter().rev()` | Back-to-front |
| `sort()`, `sort_unstable()` | Sorts in place |
| `sort_by_key(f)` | Sorts in place by a computed key |
| `contains(&x)` | Membership test (linear scan) |
| `binary_search(&x)` | Fast search on a sorted slice |

### String sources

| Method | Yields |
| --- | --- |
| `lines()` | Each line, without the `\n` |
| `split(p)` | Pieces between each `p` |
| `split_whitespace()` | Pieces between any run of spaces, tabs or newlines |
| `split_once(p)` | `Option<(&str, &str)>`, split at the first `p` |
| `chars()` | Each `char` |
| `bytes()` | Each `u8` |
| `char_indices()` | `(byte_index, char)` pairs |

### Quick examples

```rust
let total: i32 = "1\n2\n3".lines().map(|l| l.parse::<i32>().unwrap()).sum();
let digits: Vec<u32> = "1234".chars().filter_map(|c| c.to_digit(10)).collect();
let rev: String = "hello".chars().rev().collect();             // "olleh"
let idx = [5, 9, 2].iter().position(|&x| x == 9);              // Some(1)
let pairs: Vec<_> = (1..=3).zip("abc".chars()).collect();      // [(1,'a'), ...]
let diffs: Vec<i32> = [1, 4, 9].windows(2).map(|w| w[1] - w[0]).collect();
```
