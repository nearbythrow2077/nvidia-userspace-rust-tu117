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
