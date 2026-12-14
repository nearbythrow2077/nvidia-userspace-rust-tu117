## Native CUDA inference on TU117

This experimental Linux amd64 release runs unmodified CUDA llama.cpp on a GTX 1650 Ti with NVIDIA kernel driver 595.112.07 and an Intel-driven display. The Rust driver exposes 75 native CUDA symbols with no vendor forwarding. It supports SM75 kernel launches, shared contexts across threads and pitched device copies.

### Run Falcon-H1R-7B

Download `nvrs-cuda-tu117-0.4.0-amd64.tar.xz` and `SHA256SUMS`. Supply a CUDA-enabled llama.cpp build and Falcon-H1R-7B-Q4_K_M.gguf separately. The launcher uses Python 3, GNU timeout and nvidia-smi for safety checks. It expects the NVIDIA display to be inactive.

```sh
sha256sum --check --ignore-missing SHA256SUMS
tar -xf nvrs-cuda-tu117-0.4.0-amd64.tar.xz
cd nvrs-cuda-tu117-0.4.0-amd64
BIN_DIR="$HOME/Projects/llama.cpp/build/bin" \
MODEL="$HOME/Downloads/Falcon-H1R-7B-Q4_K_M.gguf" \
./run-falcon.sh "Calculate 567234+676243"
```

The launcher scopes the library path to llama-cli, enables device-only 2D copies, disables graph capture and limits the session to 15 minutes. Keep this library out of system paths. The separate Debian package contains the private userspace library, C header and nvrs demos. CUDA inference uses the archive above.

### Validation and limitations

Falcon offloaded 30 of 45 layers with Flash Attention, Q8_0 caches and an 8192-token context. The paired comparison in `falcon.json` checks the generated response against the installed NVIDIA driver. The [CUDA ledger](https://github.com/nearbythrow2077/nvidia-userspace-rust-tu117/blob/v0.4.0/evidence/parity/cuda-ledger.md) lists the remaining 663 missing exports.

The unfiltered ggml suite stops after 1,419 successes at a matrix multiplication requesting 57,856 bytes of shared memory. A 48 KiB launch guard remains in place after an earlier GPU scheduler fault. Streams execute serially. The partial 2D lookup is opt-in and covers linear device memory only.
