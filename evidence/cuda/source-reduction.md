# TU117 source reduction

The starting point is d6bad03. The reduction shares NVML device validation
and RM access, CUDA result publication, procedure version checks, callback
tables and allocation teardown. The Rust build still has no external
dependencies. No exports were removed or switched to forwarding.

| Scope | Before | After | Reduction |
|---|---:|---:|---:|
| Production Rust lines | 7,528 | 6,773 | 10.03% |
| Production Rust excluding blank and line-comment lines | 6,370 | 5,687 | 10.72% |
| Production Rust bytes | 265,229 | 244,267 | 7.90% |
| All Rust lines in src, including tests | 8,679 | 7,924 | 8.70% |
| Tracked Rust, Python, shell, C, headers and CUDA lines | 15,210 | 14,455 | 4.96% |

Production counts use each file under `src` up to the first
`#[cfg(test)]`. All 21 embedded test sections were compared byte for byte.
The broad count uses `git ls-files '*.rs' '*.py' '*.sh' '*.c' '*.h' '*.cu'`
and includes validation, examples, packaging, tools and source in evidence.
No tests or validation files changed. The 50% target for production Rust
would require removing a further 3,009 lines. A search for duplicate
four-line blocks still found some small repeated checks and declarations.
It provided no evidence that another 3,009 lines could be removed through
deduplication alone.

## Checks

* Cargo tests including ignored tests passed with default, driver-abi
  and all features (64, 65 and 64 tests). Formatting and Clippy passed.
* All six offline validators passed. The live NVML device and lifecycle
  probes matched the installed driver. Two short 15-case NVML latency
  comparisons varied in both directions, including for functions whose
  instruction sequences were unchanged.
* CUDA device metadata including attributes 1 through 129, 2,670 existing
  lookup comparisons, 264 memory stress cases, runtime probes, pitched
  copies, threaded contexts, Stories15M and 58 ggml ADD cases passed.
  The native and interop builds both matched NVIDIA on the six runtime probes.
* A separate comparison of cuGetProcAddress_v2 against d6bad03 checked
  return status, query status and the symbol at the returned address.
  All 49,500 combinations matched across 75 names, 66 versions around
  API boundaries, flags 0 through 4 and both device-only 2D copy settings.
* The full unfiltered native ggml test-backend-ops run still aborted
  after 1,419 passes at the [unsupported MUL_MAT](ggml-linkage.md).
  Baseline and reduced logs are byte-identical, with Evidence ID
  `ev_d1d4f2e5c5dfb6c5a689ac24caacd5b3cac9ed5d392ff902bbb24a7618b33785`.
  No new GPU Xid was reported.

## Falcon-H1R-7B Q4_K_M on GTX 1650 Ti

The [performance baseline](falcon-performance.md) describes the machine
and workload. All measurements here use llama-cli, a 49-token prompt,
greedy sampling, seed 1234, Flash Attention, Q8_0 KV, 8192 context,
512 batch and microbatch, one sequence and CUDA graphs off. Each completed
turn had 272 decode tokens and the same SHA-256 response Evidence ID
`ev_be63e0ddccf34307389d586aa8cc30a13e278fd1d3006f8952b307208ee10c73`.
The new native library has SHA-256 Evidence ID
`ev_540349e23cf8ef2764006db52bcb616a5f5167b3dec0782972a437819fb45add`.
Baseline and NVIDIA library hashes match the hot and vendor entries in
[the earlier data](c5-live/falcon-speed.json).

Each row gives three wall times (including preflight, startup and shutdown)
and the corresponding generation rates. Prompt and generation rates are
in tokens/s. Each median is calculated separately.

| Layers and driver | Seconds | Median seconds | Median prompt | Decode rates | Median decode |
|---|---|---:|---:|---|---:|
| 30 baseline | 32.69, 32.58, 31.97 | 32.58 | 24.80 | 9.72, 9.64, 9.74 | 9.72 |
| 30 reduced | 32.56, 31.92, 32.49 | 32.49 | 24.17 | 9.63, 9.77, 9.71 | 9.71 |
| 30 NVIDIA | 26.92, 27.01, 26.78 | 26.92 | 26.51 | 11.62, 11.60, 11.70 | 11.62 |
| 34 baseline | 26.36, 25.25, 25.24 | 25.25 | 28.13 | 12.52, 12.82, 12.85 | 12.82 |
| 34 reduced | 24.30, 24.11, 24.35 | 24.30 | 29.09 | 13.37, 13.45, 13.38 | 13.38 |
| 34 repeat baseline | 25.976, 25.162, 25.171 | 25.171 | 28.23 | 12.77, 12.84, 12.84 | 12.84 |
| 34 repeat reduced | 25.302, 25.111, 25.441 | 25.302 | 28.36 | 12.74, 12.88, 12.67 | 12.74 |
| 34 repeat NVIDIA | 22.691, 22.588, 22.696 | 22.691 | 31.50 | 14.07, 14.05, 13.95 | 14.05 |

The first 34-layer runs used the same external wall timer before and after
the refactor. In a later session the 30-layer trials rotated all three
drivers. The 34-layer repeat used the paired benchmark for NVIDIA and Rust,
then the same measurement function for the saved d6bad03 library. The
original unmodified 30-layer validator also passed at 9.76 tokens/s on
the final Rust build and 11.70 on NVIDIA. A prior run of intermediate
commit 48365d9 measured 8.08 tokens/s. That result did not recur on the
final build.

The repeat showed a 0.78% decrease in median decode rate and a 0.52%
increase in median wall time at 34 layers. The direction differed across
sessions. These short samples do not establish either a repeatable
regression or strict speed equivalence. To repeat the NVIDIA comparison
use `python3 tools/benchmark_falcon.py --layers 34 --outdir target/new-34`
with a fresh directory. The source reduction did not shrink the linked
native driver, which grew from 5,812,344 to 5,812,904 bytes.
