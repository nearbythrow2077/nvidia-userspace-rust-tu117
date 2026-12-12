#!/bin/sh
# Link once to the vendor SDK and run exactly the same program twice.
set -eu
cd "$(dirname "$0")/.."
tools/build_cuda.sh
out="$PWD/target/cuda"
oracle=/usr/lib/x86_64-linux-gnu/libcuda.so.595.112.07
unset LD_LIBRARY_PATH LD_PRELOAD
cc -Wall -Wextra -Werror validation/cuda/metadata.c "$oracle" -o "$out/metadata"

check_loaded() {
    actual=$(ldd "$out/metadata" | awk '$1 == "libcuda.so.1" {print $3}')
    test -n "$actual" && test "$(realpath -e "$actual")" = "$(realpath -e "$1")" || {
        echo "Unexpected libcuda mapping: $actual (expected $1)" >&2
        exit 1
    }
}
check_loaded "$oracle"
timeout -k 2s 10s "$out/metadata" > "$out/vendor.txt"
(
    export LD_LIBRARY_PATH="$out"
    check_loaded "$out/libcuda.so.1"
    timeout -k 2s 10s "$out/metadata" > "$out/rust.txt"
)
diff -u "$out/vendor.txt" "$out/rust.txt"
cat "$out/rust.txt"
timeout -k 2s 30s python3 validation/verify_cuda.py --original "$oracle" \
    --library "$out/libcuda.so.1" --out "$out/metadata.json"
