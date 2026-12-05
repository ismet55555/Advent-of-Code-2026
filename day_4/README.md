# Scribbles and Notes for This Day

<https://adventofcode.com/2026/day/4>

## Part 1

- Barcodes consist of an ordered list of any of six colors:
  - red (r)
  - orange (o)
  - yellow (y)
  - green (g)
  - blue (b)
  - violet (v).
- Barcodes seem to be repeated patterns of color codes
- Give the printer the shortes sequence in the barcode
  - `rgbrgbrgbr` -> `rgb`
- Missing/illegible color: `?`
  - Example: `o??v???y`
- Missing colors can be any color
- We have to prived the minimum instruction pattern
- Pattern does not have to complete at the end

- Looks like a compression problem

Examples:

- `rgbrgbrgbr` - 3 min instruction pattern - `rgb` --> `rgbrgbrgbr`
- `?rv` - 2 min instruction pattern - `vr` --> `vrv`
- `o??v???y` - 5 min instruction pattern - `ovyvo` --> `ovyvoovy`
- `??bg?v??` - 4 min instruction pattern - `bvbg` --> `bvbgbvbg`
- `??b?????` - 1 min instruction pattern - `b` --> `bbbbbbbb`
- `???` - Any instruction - `r` --> `rrr`

- Final: `(3 + 2 + 5 + 4 + 1 + 1) = 16`

### Notes

- **case 1:** if all `?` or all but one letter is `?`, yields 1 instruction
  - do this first, remove from list
- **case 2:** if no `?` - look for smallest repeating patterns
- **case 3:** Everything else needs combinations of given color
  - There are only limited number of colors `roygbv` (6) - could brute force replace
  - combinations? itertools?
  - Function that can find repeating patterns

- Can we assume that the pattern always starts at index 0 --> probably ...

## Part 2

- Just feed the single barcode back into the combination finder then into
  the pattern finder
- ... But that does not work, i get memory allocation problem when trying
  to create all those combinations!! damn ...
- Skipping ...
