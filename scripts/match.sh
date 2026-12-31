#!/usr/bin/env bash
# Play a match between two versions of octarine and print the Elo difference.
#
# Usage: scripts/match.sh <new> <old> [rounds]
#   <new>, <old>  a git revision (e.g. HEAD, v0.1.0), "." for the working tree,
#                 or "stockfish:1350" for Stockfish limited to that Elo;
#                 add "+feature,feature" to build with Cargo features
#   rounds        pairs of games, each opening is played with both colors (default: 200,
#                 or 5000 at most with SPRT)
#
# Environment: TC (time control, default 10+0.1), CONCURRENCY (default: half the cores),
#              FASTCHESS_DIR (default: ~/tools/fastchess),
#              SPRT (e.g. SPRT=0,20): stop as soon as the games tell whether <new> gains
#              0 Elo (H0) or 20 Elo (H1), with a 5 % risk of error on each side
set -euo pipefail

if [[ $# -lt 2 ]]; then
    sed -n '2,15s/^# \{0,1\}//p' "$0"
    exit 1
fi

new=$1
old=$2
sprt=()
if [[ -n ${SPRT:-} ]]; then
    if [[ ! $SPRT =~ ^-?[0-9]+(\.[0-9]+)?,-?[0-9]+(\.[0-9]+)?$ ]]; then
        echo "SPRT must be two Elo values, e.g. SPRT=0,20" >&2
        exit 1
    fi
    sprt=(-sprt elo0="${SPRT%,*}" elo1="${SPRT#*,}" alpha=0.05 beta=0.05 model=logistic)
fi
rounds=${3:-${SPRT:+5000}}
rounds=${rounds:-200}
tools=${FASTCHESS_DIR:-$HOME/tools/fastchess}
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
out=$root/target/match
mkdir -p "$out"

# Builds a version and prints the path of its binary.
build() {
    local rev=${1%%+*} features="" name src bin
    if [[ $1 == *+* ]]; then
        features=${1#*+}
    fi
    if [[ $rev == . ]]; then
        name=worktree
        src=$root
    else
        name=$(git -C "$root" rev-parse --short "$rev^{commit}")
        src=$out/src-$name
        if [[ ! -e $src/Cargo.toml ]]; then
            mkdir -p "$src"
            git -C "$root" archive "$name" | tar -x -C "$src"
        fi
    fi
    bin=$out/octarine-$name${features:++$features}
    if [[ $rev == . || ! -x $bin ]]; then
        (cd "$src" && CARGO_TARGET_DIR=$out/build-$name cargo build --release --quiet \
            ${features:+--features "$features"})
        cp "$out/build-$name/release/octarine" "$bin"
    fi
    echo "$bin"
}

# Fills the array `engine` with the fastchess arguments of a version.
describe() {
    local label=$1 rev=$2 bin
    if [[ $rev == stockfish:* ]]; then
        engine=(-engine cmd="$(command -v stockfish || echo /usr/games/stockfish)"
            name="stockfish-${rev#*:}"
            option.UCI_LimitStrength=true option.UCI_Elo="${rev#*:}")
    else
        bin=$(build "$rev")
        engine=(-engine cmd="$bin" name="$label-$(basename "$bin")")
    fi
}

describe new "$new"
new_engine=("${engine[@]}")
describe old "$old"
old_engine=("${engine[@]}")

cd "$out"
"$tools/fastchess" \
    "${new_engine[@]}" \
    "${old_engine[@]}" \
    -each tc="${TC:-10+0.1}" \
    -openings file="$tools/noob_3moves.epd" format=epd order=random \
    -rounds "$rounds" -repeat "${sprt[@]}" \
    -concurrency "${CONCURRENCY:-$(($(nproc) / 2))}" \
    -pgnout file="$out/last-match.pgn" append=false
