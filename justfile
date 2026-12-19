# List available recipes
default:
    @just --list

# Run a day: `just run 1 test` or `just run 1` (real input)
run day kind="input":
    cargo run --release --quiet --bin $(printf '%02d' {{day}}) -- {{kind}}

# Run a day's #[test] functions: `just test 1`
test day:
    cargo test --quiet --bin $(printf '%02d' {{day}})

# Time each part of every day with an input, in ms (release build): `just bench`
bench:
    @cargo build --release --quiet --bins
    @uv run --no-project bench.py

# Download a day's input and create its files: `just fetch 2`
fetch day:
    uv run fetch.py {{day}}

# Compare your answers to the reference solutions: `just check 1`
check day:
    uv run --quiet --group reference reference/check.py {{day}}

# Show a day's puzzle text (saved to data/prose/): `just prose 8`, `just prose 8 --refresh`
prose day *args:
    @uv run --quiet prose.py {{day}} {{args}}

# Submit an answer: `just submit 5` (next unsolved part), `just submit 5 2`
submit day *args:
    uv run submit.py {{day}} {{args}}
