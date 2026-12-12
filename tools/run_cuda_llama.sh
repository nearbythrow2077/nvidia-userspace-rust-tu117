#!/bin/sh
# Keep the experimental Driver API and graph setting local to llama-simple.
set -eu
cd "$(dirname "$0")/.."
ulimit -c 0
bin=${BIN_DIR:-"$HOME/Projects/llama.cpp/build/bin"}
model=${MODEL:-"$PWD/target/ref/stories15M-q4_0.gguf"}
if [ ! -x "$bin/llama-simple" ] || [ ! -r "$model" ]; then
    echo "Set BIN_DIR to a CUDA llama.cpp bin directory and MODEL to a readable GGUF." >&2
    exit 1
fi
tools/build_cuda.sh >&2
PYTHONPATH=validation python3 -c 'from verify_cuda_memory import preflight; preflight()'
exec timeout -k 2s 30s env -u LD_PRELOAD LD_LIBRARY_PATH="$PWD/target/cuda" \
    GGML_NO_BACKTRACE=1 GGML_CUDA_DISABLE_GRAPHS=1 \
    "$bin/llama-simple" -m "$model" -ngl 99 -n 16 "${*:-Once upon a time}"
