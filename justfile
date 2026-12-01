# Layout: <year>/<lang>/... with puzzle inputs shared in <year>/inputs/dayNN[.test].txt
# Every solution reads its input from stdin.

# list recipes
default:
    @just --list

# run a solution: just run 2023 go 5 [test]
run year lang day mode="input":
    #!/usr/bin/env bash
    set -euo pipefail
    d=$(printf "day%02d" "{{day}}")
    case "{{mode}}" in
      input) in="{{justfile_directory()}}/{{year}}/inputs/$d.txt" ;;
      test)  in="{{justfile_directory()}}/{{year}}/inputs/$d.test.txt" ;;
      *)     echo "mode must be 'input' or 'test'" >&2; exit 1 ;;
    esac
    [ -s "$in" ] || { echo "missing or empty input: $in" >&2; exit 1; }
    cd "{{justfile_directory()}}/{{year}}/{{lang}}"
    case "{{lang}}" in
      go)   go run "./$d" < "$in" ;;
      rust) cargo run -q --release -p "aoc{{year}}" --bin "$d" < "$in" ;;
      *)    echo "no runner for language '{{lang}}'" >&2; exit 1 ;;
    esac

# scaffold a day from templates/, creating the language project if needed: just new 2026 rust 1
new year lang day:
    #!/usr/bin/env bash
    set -euo pipefail
    root="{{justfile_directory()}}"
    proj="$root/{{year}}/{{lang}}"
    d=$(printf "day%02d" "{{day}}")
    case "{{lang}}" in
      go)
        [ -f "$proj/go.mod" ] || { mkdir -p "$proj"; (cd "$proj" && go mod init "aoc{{year}}"); }
        src="$root/templates/main.go"; dst="$proj/$d/main.go" ;;
      rust)
        # picked up automatically by the root workspace (members = ["*/rust"])
        [ -f "$proj/Cargo.toml" ] || { mkdir -p "$proj"; printf '[package]\nname = "aoc{{year}}"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n' > "$proj/Cargo.toml"; }
        src="$root/templates/main.rs"; dst="$proj/src/bin/$d.rs" ;;
      *) echo "no template for language '{{lang}}'" >&2; exit 1 ;;
    esac
    [ -e "$dst" ] && { echo "already exists: $dst" >&2; exit 1; }
    mkdir -p "$(dirname "$dst")" "$root/{{year}}/inputs"
    cp "$src" "$dst"
    touch "$root/{{year}}/inputs/$d.txt" "$root/{{year}}/inputs/$d.test.txt"
    echo "created $dst"
    echo "paste the sample into {{year}}/inputs/$d.test.txt, then: just input {{year}} {{day}}"

# download your puzzle input (export AOC_SESSION=<session cookie> first): just input 2026 1
input year day:
    #!/usr/bin/env bash
    set -euo pipefail
    : "${AOC_SESSION:?set AOC_SESSION to your adventofcode.com session cookie}"
    out="{{justfile_directory()}}/{{year}}/inputs/$(printf "day%02d" "{{day}}").txt"
    mkdir -p "$(dirname "$out")"
    curl -fsS -A "aoc-justfile input fetcher" -b "session=$AOC_SESSION" \
      "https://adventofcode.com/{{year}}/day/{{day}}/input" -o "$out.tmp"
    mv "$out.tmp" "$out"
    echo "saved $out"

# build/check every language project in every year
check:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{justfile_directory()}}"
    for m in */go/go.mod; do (cd "$(dirname "$m")" && echo "== $(dirname "$m")" && go vet ./...); done
    # check, not build: years share a workspace target/ and reuse bin names like day01
    echo "== rust workspace" && cargo check -q --workspace
