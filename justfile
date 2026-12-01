# List available recipes
default:
    @just --list

# Run a day: `just run 1 test` or `just run 1` (real input)
run day kind="input":
    cargo run --release --quiet --bin $(printf '%02d' {{day}}) -- {{kind}}

# Run a day's #[test] functions: `just test 1`
test day:
    cargo test --quiet --bin $(printf '%02d' {{day}})

# Download a day's input and create its files: `just fetch 2`
fetch day:
    uv run fetch.py {{day}}

# Compare your answers to the reference solutions: `just check 1`
check day:
    uv run --quiet reference/check.py {{day}}

# Submit an answer: `just submit 5` (next unsolved part), `just submit 5 2`
submit day *args:
    uv run submit.py {{day}} {{args}}
