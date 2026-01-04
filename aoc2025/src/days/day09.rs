use crate::input;
use std::collections::HashMap;

pub fn solve() -> (Option<usize>, Option<usize>) {
    let input = input::DAY_9_INPUT;

    // Keep track of the edges of the map (min-max tile coordinates)
    let mut x_min = usize::MAX;
    let mut x_max = 0;
    let mut y_min = usize::MAX;
    let mut y_max = 0;

    let mut tiles = Vec::new();
    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let mut parts = line.split(",");
        let x: usize = parts
            .next()
            .expect("split will give at least one result")
            .parse()
            .unwrap();
        let y: usize = parts.next().expect("at least 1 comma").parse().unwrap();

        if x > x_max {
            x_max = x;
        } else if x < x_min {
            x_min = x;
        }
        if y > y_max {
            y_max = y;
        } else if y < y_min {
            y_min = y;
        }

        tiles.push((x, y));
    }

    // eprintln!("Tiles: {:?} / {:?} / {:?}", tiles[0], tiles[1], tiles[2]);
    // eprintln!("bounds : x in [{x_min}..{x_max}] -  y in [{y_min}..{y_max}]");

    // We would like tiles to start with an horizontal edge, regardless of the input
    while tiles[0].1 != tiles[1].1 {
        // This is quite inefficient, but just an optional one-off.
        let tile_0 = tiles.remove(0);
        tiles.push(tile_0);
    }
    let mut areas = Vec::new();
    for (i, tile_i) in tiles.iter().enumerate() {
        for (j, tile_j) in tiles.iter().enumerate().skip(i + 1) {
            areas.push((i, j, area(tile_i, tile_j)));
        }
    }

    areas.sort_by_key(|(_, _, a)| 0 - *a as isize);

    // Horizontal edges with that format (y, (x_from, x_to))
    let mut horizontal_edges: Vec<(usize, (usize, usize))> = Vec::with_capacity(tiles.len() / 2);
    let mut it = tiles.iter();

    while let (Some(from), Some(to)) = (it.next(), it.next()) {
        debug_assert!(from.1 == to.1, "expected tiles to be the same y");

        let start = from.0.min(to.0);
        let end = from.0.max(to.0);
        horizontal_edges.push((from.1, (start, end)));
    }

    // Vertical edges with similar format x -> (y_from, y_to)
    //
    // We look up individual values here (and do not need sorting)
    // so we use a HashMap instead
    let mut vertical_edges: HashMap<usize, (usize, usize)> = HashMap::new();
    let mut it = tiles.iter();
    let _ = it.next();

    while let (Some(from), Some(to)) = (it.next(), it.next()) {
        debug_assert!(
            from.0 == to.0,
            "expected tiles to be the same x, with a 1 offset"
        );

        let start = from.1.min(to.1);
        let end = from.1.max(to.1);
        vertical_edges.insert(from.0, (start, end));
    }
    let start = tiles[0].1.min(tiles.last().unwrap().1);
    let end = tiles[0].1.max(tiles.last().unwrap().1);
    vertical_edges.insert(tiles[0].0, (start, end));
    horizontal_edges.sort_unstable_by_key(|&(y, _)| y);

    // Pre compute what's outside on the grid:
    // Format: (x, (y_from, y_to))
    let mut outside_regions: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();

    // No need to compute outside of the range of the figure, we'll never get rectangles with
    // coordinates outside of the shape, so we won't have to check if it is outside.
    // the . will be marked as outside in our HashMap
    //
    //   .....#XXX#
    //   .....X   X
    //   #XXXX#   X
    //   X        X
    //   #XXXXXX# X
    //   .......X X
    //   .......#X#
    //
    // 2: [(1, 2), (6, 7)],
    // 3: [(1, 2), (6, 7)],
    // 4: [(1, 2), (6, 7)],
    // 5: [(1, 2), (6, 7)],
    // 6: [(1, 2), (6, 7)]}
    // 7: [(6, 7)],
    // 8: [(6, 7)],
    //

    // This takes lots of time, not sure how long.
    for x in x_min..=x_max {
        let mut currently_outside = false;
        let mut ranges: Vec<(usize, usize)> = Vec::new();

        for y in y_min..=y_max {
            let mut edges = 0;
            let mut on_edge = false;
            let mut previous_edge: Option<(usize, usize)> = None;

            if let Some(e) = vertical_edges.get(&x) {
                if e.0 <= y && e.1 >= y {
                    currently_outside = false;
                    continue;
                }
            }

            for edge in &horizontal_edges {
                if edge.0 > y {
                    break;
                }

                if edge.1 .0 <= x && edge.1 .1 >= x {
                    match previous_edge {
                        Some(p) if p.0 == edge.1 .1 || p.1 == edge.1 .0 => {
                            previous_edge = Some(edge.1)
                        }
                        _ => {
                            edges += 1;
                            previous_edge = Some(edge.1);
                        }
                    }
                    if edge.0 == y {
                        on_edge = true;
                    }
                }
            }

            if edges % 2 == 0 && !on_edge {
                if ranges.is_empty() || !currently_outside {
                    ranges.push((y, y));
                } else {
                    let last = ranges.last_mut().expect("No empty vecs");
                    last.1 = y;
                }
                currently_outside = true;
            } else {
                currently_outside = false;
            }
        }

        if !ranges.is_empty() {
            outside_regions.insert(x, ranges);
        }
    }

    // Now go through the areas, find the first one that is "inside"
    // to find inside, we convert the tiles into vertical intervals
    // that we then check if we have an odd number since the start of the "grid" at x = 0
    //
    let mut part_2_total: Option<usize> = None;
    for area in &areas {
        if is_inside(&tiles[area.0], &tiles[area.1], &outside_regions) {
            part_2_total = Some(area.2);
            break;
        }
    }

    let part_1_total = Some(areas[0].2);

    (part_1_total, part_2_total)
}

fn area(lhs: &(usize, usize), rhs: &(usize, usize)) -> usize {
    let x_offset = (lhs.0 as isize - rhs.0 as isize).abs() + 1;
    let y_offset = (lhs.1 as isize - rhs.1 as isize).abs() + 1;

    (x_offset * y_offset).try_into().unwrap()
}

fn is_inside(
    lhs: &(usize, usize),
    rhs: &(usize, usize),
    outside_regions: &HashMap<usize, Vec<(usize, usize)>>,
) -> bool {
    let x_lower_bound = lhs.0.min(rhs.0);
    let x_upper_bound = lhs.0.max(rhs.0);
    let y_lower_bound = lhs.1.min(rhs.1);
    let y_upper_bound = lhs.1.max(rhs.1);

    for x in x_lower_bound..=x_upper_bound {
        if let Some(ranges) = outside_regions.get(&x) {
            for range in ranges {
                // Check if the outside range intersects with the rectangle range
                if !(y_upper_bound < range.0 || y_lower_bound > range.1) {
                    return false;
                }
            }
        }
    }

    true
}
