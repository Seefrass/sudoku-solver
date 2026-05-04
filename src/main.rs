use sat::{solver::Solver, Literal};
use std::io;
use std::process;

#[cfg(feature = "extra")]
use regex::bytes::Regex;
#[cfg(feature = "extra")]
use std::time;

fn main() {
    let mut buffer = String::new();

    loop {
        if io::stdin().read_line(&mut buffer).unwrap() <= 1 {
            break;
        }

        #[cfg(feature = "extra")]
        {
            let re = Regex::new(r"^\d{81}\n$").unwrap();
            if !re.is_match(buffer.as_bytes()) {
                break;
            }
        }

        #[cfg(feature = "extra")]
        let start = time::SystemTime::now();

        match solve(buffer.trim()) {
            None => println!("Unsatisfiable!"),
            Some(result) => println!("{}", result),
        };

        #[cfg(feature = "extra")]
        println!("time: {:.3}s", start.elapsed().unwrap().as_secs_f64());

        buffer.clear();
    }
}

fn solve(sudoku: &str) -> Option<String> {
    let mut inst = sat::Instance::new();
    let numbers: Vec<Vec<Literal>> = (0..9)
        .map(|_| (0..81).map(|_| inst.fresh_var()).collect())
        .collect();

    for n in 0..9 {
        // >= 1 in each row
        for i in 0..9 {
            inst.assert_any(&numbers[n][(i * 9)..(i * 9) + 9]);
        }
        // <= 1 in each row
        for i in 0..9 {
            for j in 0..9 {
                for j_prime in (j + 1)..9 {
                    inst.assert_any(&[!numbers[n][i * 9 + j], !numbers[n][i * 9 + j_prime]]);
                }
            }
        }
        // <= 1 in each column
        for j in 0..9 {
            for i in 0..9 {
                for i_prime in (i + 1)..9 {
                    inst.assert_any(&[!numbers[n][i * 9 + j], !numbers[n][i_prime * 9 + j]]);
                }
            }
        }
        // <= 1 in each 3x3 square
        for i in [0, 3, 6] {
            for j in [0, 3, 6] {
                for x in 0..3 {
                    for y in 0..3 {
                        //holy spaghetti code :(
                        for x_prime in 0..3 {
                            for y_prime in 0..3 {
                                if x != x_prime && y != y_prime {
                                    inst.assert_any(&[
                                        !numbers[n][(i + x) * 9 + (j + y)],
                                        !numbers[n][(i + x_prime) * 9 + (j + y_prime)],
                                    ]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // <= 1 of any number in each space
    for i in 0..9 {
        for j in 0..9 {
            for x in 0..9 {
                for y in (x + 1)..9 {
                    inst.assert_any(&[!numbers[x][i * 9 + j], !numbers[y][i * 9 + j]]);
                }
            }
        }
    }

    //add initial values
    sudoku
        .chars()
        .map(|c| c.to_digit(10).unwrap() as usize) //fix this
        .enumerate()
        .for_each(|(i, n)| {
            if n != 0 {
                inst.assert_any(&[numbers[n - 1][i]]);
            }
        });

    let solver = sat::solver::Dimacs::new(|| {
        let mut c = process::Command::new("minisat");
        c.stdout(std::process::Stdio::null());
        #[cfg(feature = "extra")]
        let c = process::Command::new("minisat");
        c
    });

    solver.solve(&inst).and_then(|a| {
        let mut result = vec![String::new(); 81];

        for n in 0..9 {
            numbers[n]
                .iter()
                .enumerate()
                .filter_map(|(idx, &l)| if a.get(l) { Some((idx, n + 1)) } else { None })
                .for_each(|(idx, n)| result[idx] = n.to_string());
        }

        Some(
            result
                .iter()
                .fold(String::from(""), |acc, s| [acc, s.to_string()].concat()),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one_solution() {
        assert_eq!(
            solve(
                "094000130000000000000076002080010000032000000000200060000050400000008007006304008"
            ),
            Some(
                "794582136268931745315476982689715324432869571157243869821657493943128657576394218"
                    .to_string()
            )
        )
    }

    #[test]
    fn test_any_solution() {
        assert!(solve(
            "000000000000000000000000000000000000000000000000000000000000000000000000000000000"
        )
        .is_some())
    }

    #[test]
    fn test_no_solution() {
        assert!(solve(
            "000000000000000000000000000000000000000000000000000000000000000000000000000000011"
        )
        .is_none())
    }
}
