#!/bin/sh
# Run Falcon-H1R through the local native CUDA driver. Keep loader settings
# scoped to this child and bound the interactive CLI session to 15 minutes.
set -eu
cd "$(dirname "$0")/.."
ulimit -c 0
bin=${BIN_DIR:-"$HOME/Projects/llama.cpp/build/bin"}
model=${MODEL:-"$HOME/Downloads/Falcon-H1R-7B-Q4_K_M.gguf"}
if [ ! -x "$bin/llama-cli" ] || [ ! -r "$model" ]; then
    echo "Set BIN_DIR to your CUDA llama.cpp bin directory and MODEL to the Falcon GGUF." >&2
    exit 1
fi
tools/build_cuda.sh >&2
PYTHONPATH=validation python3 -c 'from verify_cuda_memory import preflight; preflight()'
exec timeout -k 4s 15m env -u LD_PRELOAD LD_LIBRARY_PATH="$PWD/target/cuda" \
    NVIDIA_USERSPACE_RE_DEVICE_2D=1 GGML_NO_BACKTRACE=1 GGML_CUDA_DISABLE_GRAPHS=1 \
    "$bin/llama-cli" -m "$model" -ngl 30 -c 8192 -fa on -ctk q8_0 -ctv q8_0 \
    -b 512 -ub 512 -np 1 --jinja -p "${*:-Calculate 567234+676243}"
