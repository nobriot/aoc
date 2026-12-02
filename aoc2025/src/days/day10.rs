use crate::input;

pub fn solve() -> (Option<usize>, Option<usize>) {
    let input = input::DAY_10_INPUT;

    // Parse the input
    let mut lights: Vec<Vec<bool>> = Vec::new();
    let mut joltages: Vec<Vec<usize>> = Vec::new();
    let mut buttons: Vec<Vec<Vec<usize>>> = Vec::new();

    for line in input.lines() {
        let mut indicator_lights: Vec<bool> = Vec::new();
        let mut joltage: Vec<usize> = Vec::new();
        let mut buttons_effects: Vec<Vec<usize>> = Vec::new();
        for group in line.split_whitespace() {
            if group.starts_with("[") {
                for c in group.chars() {
                    match c {
                        '.' => indicator_lights.push(false),
                        '#' => indicator_lights.push(true),
                        '[' | ']' => {},
                        _ => unreachable!("Input parsing gone wrong"),
                    }
                }
            } else if group.starts_with("(") {
                let numbers = group.trim_start_matches('(');
                let numbers = numbers.trim_end_matches(')');

                let mut button_effect: Vec<usize> = Vec::new();
                for digits in numbers.split(",") {
                    button_effect.push(digits.parse::<usize>()
                                             .expect("input gives us valid digits in parentheses"));
                }
                buttons_effects.push(button_effect);
            } else if group.starts_with("{") {
                let numbers = group.trim_start_matches('{');
                let numbers = numbers.trim_end_matches('}');

                for digits in numbers.split(",") {
                    joltage.push(digits.parse::<usize>()
                                       .expect("input gives us valid digits in curly braces"));
                }
            } else {
                panic!("Input containing unexpected tokens: {line}");
            }
        }

        lights.push(indicator_lights);
        joltages.push(joltage);
        buttons.push(buttons_effects);
    }

    debug_assert_eq!(lights.len(), buttons.len(), "Length mismatch !");

    let mut part1 = 0;
    for i in 0..lights.len() {
        part1 += configure_lights(&lights[i], &buttons[i]);
    }

    let mut part2 = 0;
    for i in 0..lights.len() {
        part2 += configure_joltages(&joltages[i], &buttons[i]);
    }

    (Some(part1), Some(part2))
}

/// It appears that we will never have to press a button more than
/// once. Pressing twice would get in an equivalent state to not pressing it at
/// all
///
/// One way to do it, is to try combinations in a brute force maner, i.e. all
/// combinations of 1 button, 2 buttons, etc. and check with the desired output.
///
/// We're kind of brute forcing here, I feel that there may be a way
/// to be "interested" in certain buttons first, then try to press
/// them to switch on the required lights, and then try the other
/// buttons to "correct" unwanted lights
///
/// So we try to press only one button at a time, then 2 buttons, etc.
/// As soon as we (by luck/brute force) reach the desired pattern, we return the
/// solution.
///
/// We try to first press "productive buttons", i.e. buttons that switch on
/// required lights
fn configure_lights(lights: &[bool], buttons: &[Vec<usize>]) -> usize {
    // eprintln!("Solving: {:?} with {:?}", lights, buttons);

    let mut button_count = 1;

    loop {
        // eprintln!("Trying button count = {:?}", button_count);
        let mut state = vec![false; lights.len()];
        let mut presses = Vec::new();
        if let Some(presses) = solve_button_presses_for_lights(lights,
                                                               &mut state,
                                                               buttons,
                                                               &mut presses,
                                                               button_count,
                                                               0)
        {
            return presses;
        }

        // Increment and try again
        button_count += 1;

        assert!(button_count <= buttons.len(), "Did not find a solution");
    }
}

/// **desired_state**: State of the ligths we want
/// **state**: State of the light to be mutated by the button press
/// **buttons**: button definitions (and their effect)
/// **pressed**: Currently pressed buttons
/// **number_of_button_to_press**: Number of more buttons that we will try
/// pressing
fn solve_button_presses_for_lights(desired_state: &[bool],
                                   state: &mut [bool],
                                   buttons: &[Vec<usize>],
                                   pressed: &mut Vec<usize>,
                                   number_of_button_to_press: usize,
                                   start_index: usize)
                                   -> Option<usize> {
    // If we pressed all the buttons, check if we got the right results
    if pressed.len() == number_of_button_to_press {
        if state == desired_state {
            return Some(pressed.len());
        }
        return None;
    }

    // else just try to press one more button, starting form the start index.
    for i in start_index..buttons.len() {
        // If already pressed, skip
        if pressed.contains(&i) {
            continue;
        }

        // Here it's not great to make a copy of the state,
        // perhaps we could keep one copy of the vec, and instead a press / undo
        // press helper.
        //
        let mut new_state = state.to_vec();
        press_button(&mut new_state, &buttons[i]);
        pressed.push(i);

        if let Some(p) = solve_button_presses_for_lights(desired_state,
                                                         &mut new_state,
                                                         buttons,
                                                         pressed,
                                                         number_of_button_to_press,
                                                         i + 1)
        {
            return Some(p);
        }

        _ = pressed.pop();
    }

    None
}

#[inline]
fn press_button(state: &mut [bool], button_def: &[usize]) {
    for &i in button_def {
        state[i] = !state[i];
    }
}

/// Solve Part 2: find the minimum total button presses such that for each
/// indicator light i the sum of presses of all buttons that toggle light i
/// equals joltage[i].
///
/// This is the integer LP:  minimise sum(x)  subject to  A*x = b,  x >= 0
///
/// A[i][j] = 1 if button j toggles light i
/// b[i]    = joltage requirement for light i
/// x[j]    = number of times button j is pressed  (non-negative integer)
///
/// Using RREF (Gaussian elimination) over integers to find pivot/free
/// variable split, then an exhaustive search over the (small, bounded) integer
/// range of the free variables.
fn configure_joltages(joltages: &[usize], buttons: &[Vec<usize>]) -> usize {
    let n = buttons.len(); // number of buttons (variables)
    let m = joltages.len(); // number of lights  (equations)
    let max_joltage = joltages.iter().copied().max().unwrap_or(0) as isize;

    // Augmented matrix [A | b] — must use signed integers for row operations
    let mut matrix: Vec<Vec<isize>> = vec![vec![0; n + 1]; m];
    for (j, button) in buttons.iter().enumerate() {
        for &i in button {
            matrix[i][j] += 1;
        }
    }
    for (i, &val) in joltages.iter().enumerate() {
        matrix[i][n] = val as isize;
    }

    print_matrix(&matrix);
    let pivots = gauss_rref(&mut matrix, n);
    // println!("After reduction");
    print_matrix(&matrix);

    let pivot_set: std::collections::HashSet<usize> = pivots.iter().map(|&(_, c)| c).collect();
    let free_cols: Vec<usize> = (0..n).filter(|c| !pivot_set.contains(c)).collect();

    find_min_sum(&matrix, &pivots, &free_cols, n, max_joltage)
}

/// Reduce the augmented matrix [A | b] (columns 0..n are A, column n is b)
/// to full Reduced Row Echelon Form using exact integer arithmetic.
/// Returns the list of (row, col) pivot positions.
fn gauss_rref(matrix: &mut [Vec<isize>], n: usize) -> Vec<(usize, usize)> {
    let m = matrix.len();
    let aug = n + 1;
    let mut pivots = Vec::with_capacity(m);
    let mut r = 0;

    for c in 0..n {
        if r >= m {
            break;
        }

        // Find first nonzero entry in column c from row r downwards
        let pivot_r = match (r..m).find(|&row| matrix[row][c] != 0) {
            Some(row) => row,
            None => continue,
        };

        matrix.swap(r, pivot_r);

        // Make pivot positive, then normalise the row by its GCD
        if matrix[r][c] < 0 {
            for x in matrix[r].iter_mut() {
                *x = -*x;
            }
        }
        row_normalize(&mut matrix[r]);
        let pivot_val = matrix[r][c];

        // Eliminate column c from every other row (full RREF, not just below)
        for row in 0..m {
            if row == r || matrix[row][c] == 0 {
                continue;
            }
            let row_val = matrix[row][c];
            let g = gcd(pivot_val.abs(), row_val.abs());
            // new_row = (pivot_val/g)*row - (row_val/g)*pivot_row  ⟹
            // new_row[c] = 0
            let mult_target = pivot_val / g;
            let mult_pivot = row_val / g;

            for k in 0..aug {
                matrix[row][k] = mult_target * matrix[row][k] - mult_pivot * matrix[r][k];
            }
            row_normalize(&mut matrix[row]);
        }

        pivots.push((r, c));
        r += 1;
    }

    pivots
}

/// Divide every element in the row by the GCD of all nonzero elements
/// to keep coefficients small during elimination.
fn row_normalize(row: &mut [isize]) {
    let g = row.iter().filter(|&&x| x != 0).map(|x| x.abs()).fold(0isize, gcd);
    if g > 1 {
        for x in row.iter_mut() {
            *x /= g;
        }
    }
}

/// Given the RREF, find non-negative integer values for all variables that
/// satisfy A*x = b and minimise sum(x).
///
/// The free variables range from 0 up to `max_joltage` (a safe upper bound:
/// each button is pressed at most as many times as the joltage of any light
/// it affects). The search space is small enough for exhaustive search.
fn find_min_sum(matrix: &[Vec<isize>],
                pivots: &[(usize, usize)],
                free_cols: &[usize],
                n: usize,
                max_joltage: isize)
                -> usize {
    let nf = free_cols.len();

    // Tighten the upper bound per free variable using pivot rows with a > 0, b
    // >= 0.
    let upper: Vec<isize> = (0..nf).map(|jj| {
                                       let fc = free_cols[jj];
                                       let mut ub = max_joltage;
                                       for &(r, _) in pivots {
                                           let a = matrix[r][fc];
                                           let b = matrix[r][n];
                                           if a > 0 && b >= 0 {
                                               ub = ub.min(b / a);
                                           }
                                       }
                                       ub
                                   })
                                   .collect();

    let mut best = isize::MAX;
    let mut fv = vec![0isize; nf];
    search_min(&mut fv, 0, &upper, matrix, pivots, free_cols, n, &mut best);

    debug_assert_ne!(best, isize::MAX, "No feasible solution found");
    best as usize
}

/// Recursively enumerate integer values for each free variable and track the
/// minimum feasible total (pivot vars + free vars).
#[allow(clippy::too_many_arguments)]
fn search_min(fv: &mut Vec<isize>,
              jj: usize,
              upper: &[isize],
              matrix: &[Vec<isize>],
              pivots: &[(usize, usize)],
              free_cols: &[usize],
              n: usize,
              best: &mut isize) {
    if jj == fv.len() {
        let mut total = fv.iter().sum::<isize>();
        for &(r, _) in pivots {
            let pv = matrix[r][n]
                     - (0..fv.len()).map(|k| matrix[r][free_cols[k]] * fv[k]).sum::<isize>();
            if pv < 0 {
                return;
            }
            total += pv;
        }
        if total < *best {
            *best = total;
        }
        return;
    }
    for v in 0..=upper[jj] {
        fv[jj] = v;
        // Prune: partial free-var sum alone already meets or exceeds current
        // best.
        if fv[..=jj].iter().sum::<isize>() >= *best {
            break;
        }
        search_min(fv, jj + 1, upper, matrix, pivots, free_cols, n, best);
    }
}

/// Greatest common divisor (Euclidean algorithm).
fn gcd(mut a: isize, mut b: isize) -> isize {
    while b != 0 {
        (a, b) = (b, a % b)
    }
    a
}

// Debug print of a matrix
fn print_matrix(matrix: &[Vec<isize>]) {
    for r in matrix {
        for c in r {
            print!("{c:>2} ");
        }
        println!();
    }
    println!();
    println!();
}
