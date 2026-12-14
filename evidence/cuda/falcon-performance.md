# Falcon-H1R-7B performance on TU117

Baseline v0.4.0 (293b333) versus the working tree, same laptop, unmodified
llama-cli and Falcon-H1R-7B-Q4_K_M, 30 GPU layers, 8192 context, Q8_0 K/V,
Flash Attention and 512 batch and microbatch. The arguments and comparison
method are in [verify_cuda_falcon.py](../../validation/verify_cuda_falcon.py).
The timed runs used the same 49-token prompt, greedy sampling, seed 1234,
one turn and 272 generation tokens. Wall time includes the display check,
loading, inference and shutdown. Throughput is from the CLI timing log.
The loader was traced with LD_DEBUG=libs. No vendor libcuda was loaded
in the Rust processes. All response bytes after the prompt and before
the timing footer matched the original SHA-256 Evidence ID
`ev_be63e0ddccf34307389d586aa8cc30a13e278fd1d3006f8952b307208ee10c73`.

## Pageable transfers

A context retains one private pinned buffer up to 1 MiB. Larger copies use
transient allocations. Copies into cached system RAM use a bulk transfer
while the channel is idle. Only a successful fence permits buffer reuse.
All DMA submissions retain the bounded wait and poisoned channel handling.

| Driver | Wall seconds | Prompt tokens/s | Decode tokens/s |
|---|---:|---:|---:|
| v0.4.0 run 1 | 35.01 | 23.13 | 9.41 |
| v0.4.0 run 2 | 34.45 | 21.82 | 9.33 |
| Reused staging | 33.12 | 25.03 | 9.56 |

In separate runs under `strace -f -yy -e trace=ioctl` with 2 and 10
output tokens, v0.4.0 made 11,862 and 12,310 NVIDIA device ioctls.
UVM range reservations (0x49) increased from 1,692 to 1,756. With
staging reuse both runs made 2,284 NVIDIA ioctls and 324 reservations.
The 448 additional calls over eight tokens disappeared. The timing
measurements above exclude strace.

Driver SHA-256 Evidence IDs in baseline and staging order are
`ev_fcdff74b352d00ebdd8232ca6b7687ba68c6c55d77c9e7833ece32347e108bd4`
and `ev_a8206ad4e3c58e279179cb7ee1ad1200661273f909fb99b001136b39ee92f3b5`.

## Launch work and placement

The vendor [initialization trace](compute-init.trace) sets the window,
SPA version, counters and local storage when the channel is configured.
The updated queue remembers the scratch base after both completion waits
succeed and sets up the compute subchannel again if that base changes.
Every grid still gets its own descriptor, cache invalidation, fences and
timeout checks. Aligned bank uploads use volatile 64-bit writes, with byte
writes for tails and unaligned destinations. The private pinned packet
buffer receives a single bulk copy before publishing the queue index.
Both loaders assign the module ID after all its function IDs under the
registry lock. A tree lookup followed by an exact membership check avoids
searching each module on every launch, including for an unloaded handle.

A separate instrumented build counted 1,136 CUDA kernel launches in each
of three consecutive decode intervals at 30 layers. The intervals included
58 device-to-device copies, eight asynchronous uploads, one asynchronous
download and 12 stream synchronizations each. The 1,136 grid fence waits
totaled about 22 ms per token. Instrumentation added logging overhead.
These diagnostic runs are excluded from the performance comparison.

The CLI uses 44 dense repeating layers plus an output layer. With 30
offloaded, blocks 0–14 remain on the CPU. Increasing the split to 34 moves
four more blocks onto CUDA0 with the original microbatch of 512. With
36, reducing the microbatch to 64 cuts the reserved CUDA compute buffer
from 104 MiB at 30 layers to 19.92 MiB. Both microbatches fit the full
49-token prompt. On this idle GTX 1650 Ti, nvidia-smi reported 130 MiB
free at 34/512 and only 28 MiB free at 36/64 during generation. Additional
clients or a larger workspace could exhaust that margin.

## What would 100× require?

The [GGUF feed-forward matrix inventory](c5-live/falcon-ffn.tsv) has SHA-256
Evidence ID `ev_27a3c8ed62df5b64b86afe1780cc4bdf8412a157c42df5ab907de96b01a59e27`.
Offsets are relative to the GGUF data section. Consecutive tensor offsets
agree with the number of 256-element blocks times 144 bytes for Q4_K
or 210 bytes for Q6_K. The Falcon-H1 graph in llama.cpp
`2ce91a907516f72be176f3bd9eb39a578b033060` uses up, gate and down
projections in each block. At the original 30-layer split, blocks
15–43 alone account for 73 Q4_K and 14 Q6_K matrices, totaling
1,983,578,112 bytes. This excludes attention, recurrent weights, the
output head and all CPU work.

The vendor clock and bus-width attributes on this device are 6,001 MHz
and 128 bits. Using [NVIDIA's peak bandwidth calculation](https://docs.nvidia.com/cuda/cuda-c-best-practices-guide/index.html#theoretical-bandwidth-calculation)
gives 6,001,000,000 × 2 × 128 / 8 = 192,032,000,000 bytes/s.
Assume single-sequence autoregressive decoding with one dense pass per
token, the existing quantization and GPU-resident weights. Even granting
128 MiB of reuse across tokens (well above this TU117's 1 MiB L2),
these matrices alone need 1,849,360,384 bytes per token from memory.
Perfect use of peak bandwidth would put this simplified bound at
103.84 tokens/s. The measured baseline of 9.39 tokens/s would require
939 tokens/s for 100×, or 1.74 TB/s just for these feed-forward weights.

This calculation rules out 100× for that execution model. It cannot
establish the fastest achievable runtime, nor does it cover speculative
decoding, changing precision or combining independent sequences into a
batch. Those change the work per generated token.

## Matched measurements

[Raw runs and library hashes](c5-live/falcon-speed.json) have Evidence ID
`ev_ef30cc86d1d774bb2052703f2722c70e0fc1a608d42d83e6465ecd5d52d8db2e`.
The file uses `base` for v0.4.0, `staged` for f529026, `hot` for the
optimized driver and `vendor` for installed NVIDIA 595.112.07.
Each pair of numbers below gives Rust first and NVIDIA second.
Rates are tokens/s. Wall time is measured in seconds.

| GPU layers | Microbatch | Generated tokens | Prompt | Decode | Wall |
|---:|---:|---:|---:|---:|---:|
| 30 (v0.4.0) | 512 | 272 | 21.82 / 26.14 | 9.39 / 11.74 | 34.56 / 26.75 |
| 30 | 512 | 272 | 24.41 / 26.14 | 9.64 / 11.74 | 32.48 / 26.75 |
| 34 | 512 | 272 | 27.90 / 31.49 | 12.66 / 14.11 | 26.03 / 22.52 |
| 35 | 512 | 254 | 30.91 / 32.80 | 13.58 / 14.92 | 23.25 / 20.24 |
| 35 | 128 | 254 | 29.20 / 33.07 | 13.59 / 14.96 | 22.66 / 20.15 |
| 36 | 64 | 270 | 30.55 / 34.62 | 14.18 / 15.90 | 22.94 / 20.07 |

The 35-layer rows are exploratory single pairs. Other rows give medians
of three uncontended trials per driver. Both 30-layer rows use the same
NVIDIA reference. An extra Rust trial at 30 layers (`hot1`, 35.09 s,
8.81 tokens/s) overlapped a diagnostic process that failed to allocate
GPU memory. Its result is retained in the JSON outside the median.

Each split produced the same full answer bytes on both drivers, including
the correct sum 1,243,477. Only 30 and 34 layers shared the original
response hash. Use decode rates to compare placements with different
lengths. With placement fixed at 30 layers the driver changes increased
decode throughput by 2.7% and cut elapsed time by 6.0%. The new 34-layer
default kept the original response and increased throughput by 34.8%
relative to v0.4.0. The 36-layer option reached 1.51× at higher memory
pressure. To repeat a comparison in a fresh directory, run
`python3 tools/benchmark_falcon.py --layers 34 --outdir target/falcon-34`.
