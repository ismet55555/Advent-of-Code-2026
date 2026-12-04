# Scribbles and Notes for This Day

<https://adventofcode.com/2026/day/2>

## Part 1

- How far will the robot's current program will take it
- Waypoints are in repeating pattern of six colors:
  - red - r
  - orange - o
  - yellow - y
  - green - g
  - blue - b
  - violet - v
- There are waypoints that keep repeating `roygbv`
  - Example: `roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv.....`
- There are program instructions that could be `obbvb`
- program instructions are applied to the repeating pattern that
  always starts at `r`

### Given Examples

For program instructuions: `obbvb`

```txt
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
^ initial robot position

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
 ^ robot travels distance 1 to next orange waypoint - 1 total

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ^ robot travels distance 3 to next blue waypoint - 4 total

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
          ^ robot travels distance 6 to next blue waypoint - 10 total

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
           ^ robot travels distance 1 to next violet waypoint - 11 total

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
                ^ robot travels distance 5 to next blue waypoint - 16 total
```

After these instructions, the robot has traveled a total distance of **16**.

Here are a few more examples:

- A robot with program `roygbv` would travel a total distance of **11**.
- A robot with program `vbgyor` would travel a total distance of **30**.
- A robot with program `vvvvvv` would travel a total distance of **35**.

## Part 2

- Stupid elves and their broken keyboards
- Rearange the order of the given colors in existing program instructions
- Get the instruction that would cause it to move the furthest
  - `o` --> `o` is 6 but next one may not have `o` so
    must settle for `r` which is 5
- so for example `rybryb` --> `rrbbyy` = total distance of 32

### Given Example

Program instructions: `rybryb`

- The robot starts at a red (`r`) waypoint.
- The first instruction in the rearranged program could be
  r (distance 6), y (distance 2), or b (distance 4), so the
  first instruction should be r.
- The next instruction could again be r (distance 6), y (distance 2),
  or b (distance 4), so the next instruction should be r.
- Next, there are no more r instructions left to use; the options are
  y (distance 2) or b (distance 4). So, the next instruction should be b.
- Now, the options are b (distance 6) or y (distance 4), so the next
  instruction should again be b.
- Finally, the only instructions left are all y, so the last two instructions
  will both be y (distance 4, then distance 6).

So, the program `rybryb` could be rearranged into `rrbbyy`,
giving a total distance of **32**.

Here are a few more examples:

- The program `vrvbvg` could be rearranged into rvvvbg, a total distance of **33**.
- The program `groovyyoyo` could be rearranged for a total distance of **55**.
- The program `roygbvroygbvroygbv` could be rearranged for a total distance of **103**.
