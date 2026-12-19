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
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build --release --quiet --bins
    ms() { awk "BEGIN{printf \"%.2f\", $1/1e6}"; }
    # time_part DAY PART: prints elapsed ns, or FAILED
    time_part() {
        local start
        start=$(date +%s%N)
        if "target/release/$1" input --part "$2" > /dev/null 2>&1; then
            echo $(( $(date +%s%N) - start ))
        else
            echo FAILED
        fi
    }
    t1=0; t2=0
    printf '%-5s %10s %10s %10s\n' day "part 1" "part 2" total
    for src in src/bin/*.rs; do
        day=$(basename "$src" .rs)
        [ -f "data/inputs/$day.txt" ] || continue
        p1=$(time_part "$day" 1)
        p2=$(time_part "$day" 2)
        if [[ $p1 == FAILED || $p2 == FAILED ]]; then
            c1=$p1; c2=$p2; [[ $c1 == FAILED ]] || c1=$(ms "$p1"); [[ $c2 == FAILED ]] || c2=$(ms "$p2")
            printf '%-5s %10s %10s %10s\n' "$day" "$c1" "$c2" -
            continue
        fi
        t1=$(( t1 + p1 )); t2=$(( t2 + p2 ))
        printf '%-5s %10s %10s %10s\n' "$day" "$(ms "$p1")" "$(ms "$p2")" "$(ms $(( p1 + p2 )))"
    done
    printf '%-5s %10s %10s %10s\n' total "$(ms "$t1")" "$(ms "$t2")" "$(ms $(( t1 + t2 )))"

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
