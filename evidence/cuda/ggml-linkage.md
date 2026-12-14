# ggml-cuda dynamic linkage on TU117

Evidence ID `ev_530347e54a39b2a4a12c80fd163b9ed36af8e6cecc37ca3bda2102e20f77792c`
identifies the local libggml-cuda.so by SHA-256. The llama.cpp checkout was
at `2ce91a907516f72be176f3bd9eb39a578b033060`. Its build cache selected
GGML_CUDA=ON and CMAKE_CUDA_ARCHITECTURES=75.

```sh
validation/verify_cuda_loader.sh
backend="$HOME/Projects/llama.cpp/build/bin/libggml-cuda.so"
nm -D --undefined-only "$backend" | grep ' U cu[A-Z]'
LD_LIBRARY_PATH="$PWD/target/cuda" timeout -k 2s 15s ldd -r "$backend"
LD_LIBRARY_PATH="$PWD/target/cuda-interop" timeout -k 2s 15s ldd -r "$backend"
```

Both targets resolved all eleven direct driver imports in ldd -r.
The native [VMM test](driver-abi.md) exercised the eight pool calls.
The optional bridge forwards the following groups.

* cuDeviceGet and cuDeviceGetAttribute
* cuMemAddressReserve and cuMemAddressFree
* cuMemGetAllocationGranularity, cuMemCreate and cuMemRelease
* cuMemMap, cuMemUnmap and cuMemSetAccess

The SDK lookup probe checked cuDriverGetVersion via cuGetProcAddress_v2.
Vendor, native and bridge returned 13020. The native pointer belonged to
the Rust ELF and the bridge pointer belonged to NVIDIA's ELF. See the
[cudart trace](cudart.md) for the dynamic lookup requirements.

## Forwarded workload results

Linux 7.0.0-44-generic, TU117, NVIDIA 595.112.07, Intel display.
Kernel execution in every successful workload below went through NVIDIA.
The [native runtime samples](tables.md) now pass separately. See the [native results](#native-full-offload-on-tu117) below for a separate
throughput comparison. The forwarded run had no GPU hang or crash.

Both shared-cudart samples, vectorAdd and matrixMul, matched NVIDIA in the
[bridge test](../../validation/verify_cuda_runtime.py). The CUDA0 ADD
filter passed 180/180 supported cases. The full test-backend-ops run
exited 0 with 23,771/23,771 supported cases passing. Another 6,999 cases
reported unsupported. BLAS and CPU were skipped by the backend filter.
The run included a q5_1 FlashAttention conversion to f16.

[Results by operation](ggml-ops.tsv) have SHA-256 Evidence ID
`ev_f3e79e4aa8f1def062e955672936d5bc749fe5a22d0d4b0c9499354c1d72e9e6`.
Counts group the test output by operation before the first parenthesis,
excluding backend summary lines. The full local log has SHA-256
`e5817523ea28e31f3c2426441770b304c05d0abc0884e5311abd3f46d293da44`.

The [inference comparison](llama-interop.json) has SHA-256 Evidence ID
`ev_eee1ac80c3b89647a847704675883f1b3e844a643ea23db05f0bda3eed43771d`.
The available IQ2_M model was MiMo V2.6 Distill Qwen 9B. Partial offload
placed 12 of 33 layers on CUDA0 with a 1370.75 MiB model buffer.
All eight runs produced byte-identical stdout beginning with
“The capital of France is Paris.” The runner checked the initialized
libcuda files in the loader log, offload and decode counts on each run.

| Path | Median decode tokens/s across four runs |
|---|---:|
| NVIDIA directly | 6.02 |
| Optional bridge | 5.97 |

These short samples used 15 timed decode steps each, alternating which
path ran first. CPU work and driver logging were present in both. The
results cannot establish a speed difference or native C5 acceptance.

## Reproduce the forwarded tests

```sh
set -e
bin="$HOME/Projects/llama.cpp/build/bin"
python3 validation/verify_cuda_runtime.py --vendor-interop
for op in ADD all; do
    set --
    if [ "$op" = ADD ]; then set -- -o ADD; fi
    PYTHONPATH=validation python3 -c 'from verify_cuda_memory import preflight; preflight()'
    timeout -k 5s 20m env -u LD_PRELOAD LD_LIBRARY_PATH="$PWD/target/cuda-interop" \
        stdbuf -oL "$bin/test-backend-ops" test -b CUDA0 "$@" >"target/ggml-$op.log" 2>&1
done
python3 validation/verify_cuda_llama.py --vendor-interop --bin-dir "$bin" \
    --model "$HOME/Downloads/MiMo-V2.6-Distill-Qwen-9B-IQ2_M.gguf" \
    --layers 12 --outdir "target/llama-$(date +%s)"
```

## Native CUDA0 elementwise tests

```sh
python3 validation/verify_cuda_ggml.py --bin-dir "$HOME/Projects/llama.cpp/build/bin" \
    --outdir "target/ggml-$(date +%s)"
```

On the same VMM-enabled build, both drivers passed all 58 float32 ADD
cases. The ordered list of successful cases has SHA-256 Evidence ID
`ev_b5715f5e0062bb4a9486ab64855c36b7ddf8c000c2fd3324c3f0c5338c047fcf`.
The runner checks successful libcuda opens via strace and compares case
names and totals. It disables CUDA graph capture in both processes.
The native process opened only the Rust driver.

The first host abort in cudaFuncGetAttributes led to the expanded
[attribute comparison](driver-abi.md). Graph capture also aborted on the
host when enabled. The wider ADD filter reached a quantized matrix-vector
kernel with 1536 bytes of static shared memory. The first Stories15M
decode needed 128 dynamic shared bytes for RMS normalization. Both
requests were rejected before submission. No GPU hang was observed.

## Native one-layer decode

With [shared memory](compute.md), unmodified llama-simple ran
[Stories15M Q4_0](https://huggingface.co/ggml-org/models/resolve/main/tinyllamas/stories15M-q4_0.gguf)
with 1/7 layers offloaded and a 9.34 MiB CUDA0 model buffer.
The [report](c5-live/stories-one.json) has SHA-256 Evidence ID
`ev_f6e90b542c1791ede3028d18bb01d52ba39e9233ab97ecef5c238eb0a45ac1f7`.
Four runs per driver matched stdout and offload counts. Median decode
was 1081 tokens/s through Rust and 2060 through NVIDIA, including CPU work.
Graph capture was disabled for both. Loader logs showed only the requested
libcuda in each process. No crash, timeout or hang during these eight runs.

```sh
GGML_CUDA_DISABLE_GRAPHS=1 GGML_NO_BACKTRACE=1 \
python3 validation/verify_cuda_llama.py --bin-dir "$HOME/Projects/llama.cpp/build/bin" \
    --model target/ref/stories15M-q4_0.gguf --layers 1 --outdir "target/story-$(date +%s)"
```

## Native full offload on TU117

On the same unmodified VMM-enabled llama.cpp build, the Rust driver ran
Stories15M Q4_0 with **7/7 layers** on CUDA0. Each process reported
12.56 MiB of CUDA0 model buffers. The loader check found only the selected
libcuda. No bridge was used. CUDA graph capture was disabled on both paths.

| Prompt and report | Rust tokens/s | NVIDIA tokens/s |
|---|---:|---:|
| [Once upon a time](c5-live/stories-full.json) | 210.74 | 1461.28 |
| [The capital of France is](c5-live/stories-second.json) | 213.40 | 1468.69 |

These are medians across four runs per driver, alternating the starting
driver. Each run requested 16 generated tokens and timed 15 decode steps.
Stdout for each prompt was byte-identical across all eight executions.
The first result began “Once upon a time, there was a little girl named
Lily.” This tests execution and consistency, not factual accuracy.
The Rust channel waits after every grid and transfer. These short runs
include that cost and are specific to this model and machine.

Report SHA-256 Evidence IDs in table order are
`ev_7f8dfe5e42f7d5b136002bb17f47e105c1849b51c9b1baa9a5393bbf76156ce6` and
`ev_399a087cb66afd10a1f75f88f072fd41d0a1510adc968f9404c8cae2e4b94c41`.

```sh
set -e
for prompt in "Once upon a time" "The capital of France is"; do
    GGML_CUDA_DISABLE_GRAPHS=1 GGML_NO_BACKTRACE=1 \
    python3 validation/verify_cuda_llama.py --bin-dir "$HOME/Projects/llama.cpp/build/bin" \
        --model target/ref/stories15M-q4_0.gguf --layers 99 --require-full-offload \
        --prompt "$prompt" --outdir "target/stories-$(date +%s%N)"
done
```

Initial host aborts identified missing softmax opt-in, same-allocation
copy and register-dependent thread limits. In a separate vendor module
probe, 616 sorted mul_mat_vec_f entries gave register and max-thread
pairs (SHA-256 Evidence ID
`ev_c816364b1e51c07e0d4e73640465292b54d992933997982a2bc4f352e73f5127`).
For example 64, 72 and 76 registers gave 1024, 896 and 768 threads.
The successful decode runs saw no GPU timeout or Xid. The separate
[shared memory exception](compute.md) limits launches to 48 KiB.

## Reusing parsed kernel metadata

The driver now retains each function's validated launch layout and
parameter storage with the uploaded code. It refreshes the grid,
shared-memory size and every argument before each synchronous launch.
The pointers passed to cuLaunchKernel are never retained. Module unload
releases the cached buffers.

Using the full-offload command above and the same binary and GGUF, the
updated medians were as follows. Each row uses four runs per driver.
All offload counts, stdout digests and decode lengths matched across
drivers for each prompt. The 195-launch stress probe also matched
all 50,700 bytes with varying grid sizes and argument values.

| Report | Rust tokens/s | NVIDIA tokens/s |
|---|---:|---:|
| [Once upon a time, before](c5-live/stories-before-cache.json) | 217.70 | 1448.53 |
| [Once upon a time, cached](c5-live/stories-optimized.json) | 422.13 | 1472.13 |
| [The capital of France is, cached](c5-live/stories-optimized2.json) | 415.49 | 1429.85 |

SHA-256 Evidence IDs in table order are
`ev_805bbe4897e50227814982ba03bacd12e74871982e2fad21516dfb64d009377f`,
`ev_1e71be00a9bb3c22aa2b63fe5395cccc6ccd983d51cff7e3f50aad2dc62d3583`
and `ev_61aa8bbaf5e4e197692407ecb44c71aabb5ca6f3d4cb6ed99a24f459442253f6`.

## Native backend coverage

Two disjoint filters passed with the same ordered success and unsupported
lists on NVIDIA and Rust. Each process opened only the requested driver.
The hashes below cover the ordered successful case lines in `cases.txt`.

| Selection | Passed | Unsupported by ggml | SHA-256 Evidence ID |
|---|---:|---:|---|
| [52 operations](../../validation/cuda/ggml-ops.txt) including all GET_ROWS | 1,611 | 48 | `ev_74b2827c870d2756a0f801ed1ebc9e10f24214fc107b167c7fef34605b138bfe` |
| ADD except IQ4_NL and IQ4_XS at n=128 | 178 | 6 | `ev_4097b17163842b64952187a2262a9e3f143acd08e82ba412084a4d93758f0106` |

```sh
bin="$HOME/Projects/llama.cpp/build/bin"
ops=$(sed 's/^/^/;s/$/$/' validation/cuda/ggml-ops.txt | paste -sd '|')
python3 validation/verify_cuda_ggml.py --bin-dir "$bin" --op "$ops" \
    --pattern '.*' --outdir "target/groups-$(date +%s)"
python3 validation/verify_cuda_ggml.py --bin-dir "$bin" --op '^ADD$' \
    --pattern '^(?!type=iq4_(nl|xs),n=128,)' --outdir "target/add-$(date +%s)"
```

The unfiltered native run on Linux 7.0.0-44-generic printed 1,419 OK
lines and no allocation failures before ggml aborted on a MUL_MAT
returning unsupported (exit 134, local log SHA-256 Evidence ID
`ev_d1d4f2e5c5dfb6c5a689ac24caacd5b3cac9ed5d392ff902bbb24a7618b33785`).
The next case after the last GET_ROWS line in the full reference log was
`ADD(type=iq4_nl,n=128,m=64)`. Tracing that case individually recorded
function attribute 8 set to 57,856 bytes and a 1×1×1 grid of 32×8×1
threads requesting that much dynamic shared memory (local trace SHA-256
Evidence ID `ev_080f7228879e9e2e9ff778a71b2a7fdaf886c5e6cb5b0e52e810e1063cb87bfb`).
The [launch guard](compute.md#opt-in-shared-memory-incident) refused it
before GPU submission. No new Xid was recorded. The second IQ4 shape
was excluded from the filtered run as a precaution. The filtered counts
overlap the unfiltered run and must not be added to it.

### Decode after the shared-memory parameter fix

With the [dynamic byte count](compute.md#exact-dynamic-shared-memory-size)
present in bank 0, both prompts retained the previous output hashes
and all seven layers on CUDA0. Four paired trials per prompt each
measured 15 decode steps. These short runs measure this specific model.

| Prompt | Median Rust tokens/s | Median NVIDIA tokens/s | Report SHA-256 Evidence ID |
|---|---:|---:|---|
| [Once upon a time](c5-live/stories-shared.json) | 416.10 | 1460.76 | `ev_8907b07728dbbc73a973c76288936ba5f5ece6a320b28152c52cda8724944bd3` |
| [The capital of France is](c5-live/stories-shared2.json) | 419.19 | 1449.45 | `ev_89dd5f3431efc629688be97136ec308683885ae9951d3dd5bf3226ef0389d377` |

## Native Falcon-H1R-7B

The CUDA build of llama-cli at the revision above generated a complete
answer to “Calculate 567234+676243” with the local Falcon-H1R-7B-Q4_K_M
GGUF. The interactive run used the following arguments and reached
1,243,477. The process exited normally on EOF. No token limit was added.

```sh
tools/run_cuda_falcon.sh "Calculate 567234+676243"
```

The [launcher](../../tools/run_cuda_falcon.sh) selects the native library
per process. It sets graph capture off and enables the partial
[device-only pitched transfer API](driver-abi.md#device-only-pitched-transfers).
It requests 30 layers, 8192 context tokens, Flash Attention, q8_0 for both
caches, 512 batch and microbatch, one parallel slot and Jinja formatting.
The 44 repeating layers and output layer split across the CPU and GPU.
The GPU held 29 repeating layers and the output layer. The 2,847.29 MiB
model buffer, 123.27 MiB KV allocation, 88.19 MiB recurrent state and
104 MiB compute buffer matched NVIDIA. The optional registration of
a 133.19 MiB host mapping returned unsupported. ggml completed using
its fallback. The Rust process loaded only target/cuda/libcuda.so.1.

A paired run used the same settings with `--temp 0 --seed 1234 --single-turn
--verbose`. Each CLI processed 49 prompt tokens and reported 272 generation
tokens. The 552 response bytes matched exactly after excluding the banner,
prompt and timing footer. Response SHA-256 Evidence ID
`ev_be63e0ddccf34307389d586aa8cc30a13e278fd1d3006f8952b307208ee10c73`.
These are single-run timings on AC/battery settings as found.

| Driver | Prompt tokens/s | Generation tokens/s |
|---|---:|---:|
| Native Rust | 21.46 | 9.43 |
| NVIDIA 595.112.07 | 26.74 | 11.67 |

Repeat the lookup and inference comparisons from the repository root.

```sh
tools/build_cuda.sh
python3 validation/verify_cuda_pitched.py
python3 validation/verify_cuda_falcon.py --outdir "target/falcon-$(date +%s)"
```

The [repeat comparison](c5-live/falcon.json) reproduced the same response
digest, token counts and offload. It measured 9.96 generation tokens/s
on Rust and 12.37 on NVIDIA. Report SHA-256 Evidence ID
`ev_febfca1a53d396a6c63018f6c61b437879ed81aee48ec2c1b912251fce40d280`.
The native driver digest matched the built artifact. Loader logs showed
one libcuda per process, with only the Rust path in the native run.

The unfiltered CUDA0 suite was also run with the device-only 2D option
enabled. It stopped after 1,419 successes at the same guarded MUL_MAT
as before. The complete log matched the pre-Falcon run byte for byte
(SHA-256 Evidence ID `ev_d1d4f2e5c5dfb6c5a689ac24caacd5b3cac9ed5d392ff902bbb24a7618b33785`).
This limitation did not interrupt either Falcon comparison.
