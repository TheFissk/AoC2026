use std::{fs, path::Path, str::FromStr, time::Instant};
pub mod utils;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    Test,
    Input,
}

impl InputKind {
    fn folder(&self) -> &'static str {
        match self {
            InputKind::Test => "tests",
            InputKind::Input => "inputs",
        }
    }
}

impl FromStr for InputKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "test" => Ok(InputKind::Test),
            "input" => Ok(InputKind::Input),
            other => Err(format!("unknown input kind '{other}'")),
        }
    }
}

pub fn read_input(day: &str, kind: InputKind) -> Result<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(kind.folder())
        .join(format!("{day}.txt"));
    fs::read_to_string(&path)
        .map_err(|err| format!("couldn't read {}: {err}", path.display()))
        .map(|s| s.replace("\r\n", "\n"))
}

// Exit with:
// 0 -> success
// 1 -> runtime failure
// 2 -> usage error (error to stderr)

fn usage_error(s: &str) -> ! {
    eprintln!("{}", s);
    std::process::exit(2)
}

pub fn run<R1: std::fmt::Display, R2: std::fmt::Display>(
    day: &str,
    p1: fn(&str, InputKind) -> R1,
    p2: fn(&str, InputKind) -> R2,
) {
    let mut args = std::env::args().skip(1);

    let mut bench = false;
    let mut is_raw = false;
    let mut part: Option<u8> = None;
    let mut input_kind = InputKind::Test;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bench" => bench = true,
            "--raw" => {
                is_raw = true;
            }
            "--part" => {
                let Some(value) = args.next() else {
                    usage_error("expect part number");
                };
                part = match value.as_str() {
                    "1" => Some(1u8),
                    "2" => Some(2u8),
                    _ => usage_error("must be 1 or 2"),
                };
            }
            "input" => input_kind = InputKind::Input,
            "test" => input_kind = InputKind::Test,
            other => usage_error(&format!("unknown argument `{}`", other)),
        }
    }
    if is_raw && part.is_none() {
        usage_error("must set part number when --raw")
    }

    let input = read_input(day, input_kind).unwrap();
    if bench {
        fn measure<T>(solve: impl FnOnce() -> T + std::panic::UnwindSafe) -> String {
            let start = Instant::now();
            match std::panic::catch_unwind(solve) {
                Ok(answer) => {
                    let elapsed = start.elapsed();
                    std::hint::black_box(answer);
                    elapsed.as_nanos().to_string()
                }
                Err(_) => "FAILED".into(),
            }
        }

        let first = measure(|| p1(&input, input_kind));
        let second = measure(|| p2(&input, input_kind));
        eprintln!("BENCH {first} {second}");
        return;
    }

    match part {
        Some(1) => {
            if !is_raw {
                print!("Part 1: ")
            }
            println!("{}", p1(&input, input_kind));
        }
        Some(2) => {
            if !is_raw {
                print!("Part 2: ")
            }
            println!("{}", p2(&input, input_kind))
        }
        _ => {
            let start = Instant::now();
            let part1 = p1(&input, input_kind);
            let elapsed1 = start.elapsed();
            let part2 = p2(&input, input_kind);
            let elapsed2 = start.elapsed() - elapsed1;
            println!("Part 1: {part1} took {elapsed1:?}");
            println!("Part 2: {part2} took {elapsed2:?}");
        }
    }
}
