# Current clock-frequency query reconstruction

This evidence covers `nvmlDeviceGetClockInfo` in the installed amd64 NVIDIA
595.99.02 NVML, SHA-256
`770e9de75c14b07cce9718b214700b10e6d6866f7383101d6fe530352543b1de`.
The implemented path is the observed ordinary physical-GPU path on GTX 1650 Ti.
It does not establish full NVML or userspace-driver parity.

## Static sources and recovered behavior

The retained REA export observation is
`evidence/performance/rea-nvmlDeviceGetClockInfo.json`, evidence ID
`ev_24ef8ea23b968f57dc72c3462103779ba759f8b158237197a397e2936d159cd8`.
It identifies public entry `0x75e00`, which calls validator `0x75cc0` after
initialization checks. These addresses are ELF virtual offsets, not reusable
runtime pointers. Additional GNU objdump excerpts here are static evidence;
they are not original source or execution observations.

- `validator.asm`, `0x75bd0..0x75dfb`: device capability/state validation occurs
  before the output-null check. The observed physical GPU takes the supported
  path, then NULL output returns 2. A capability failure can instead return 3,
  and a GPU-lost result 15 can precede output validation. These unimplemented
  alternate capability paths are explicit gaps. The helper directly reads the
  handle; initialized NULL handles crash the original (see dynamic evidence).
- `evidence/performance/dispatch.json` and `clock-method.asm`: the observed
  device context dispatch at context+0x170/table+0x20 selects `0x10e930`, whose
  ordinary backend calls the frequency implementation at `0x1080b0`.
- `discovery.asm`, initialization at `0x10ce90`, and
  `evidence/performance/clock-type-map.asm`, `0x10d130`: first lookup initializes
  four entries in order (graphics, SM, memory, video). Each entry caches its
  own result, including failures. Repeated/invalid enum lookups reuse the cache;
  an out-of-range enum returns 3 after cache initialization.
- `domain-discovery.asm`, `0x10c900`: a cached supported-domain request uses
  command `0x20809009`, eight bytes, initially all zero; returned word1 is the
  support mask. Graphics maps to API bit1, SM to bit2 if present else bit1,
  memory to bit4, video to bit8. Missing domains return 3. The ordinary mapping
  request is command `0x20809064`, 520 zeroed bytes with word1=1 and word2=API
  domain. Returned word3 is the hardware mask, word5 the percentage scale.
- `frequency.asm`, `0x1080b0..0x10842b`: command `0x20809004` uses 1544 initially
  zeroed bytes, word1=1, word3=hardware mask. Returned word4 is multiplied by
  the cached scale in u64 and divided by 100. The quotient is truncated to u32
  **before** division by 1000. Only success writes the four-byte public output.
  Ordinary RM statuses and transport retries use the common recovered policy.

The Rust cache is shared with utilization's clock-domain lookup. It lives per
physical device within the driver's session. Tests below compare independent
clock sequences; mixed clock/utilization ordering is not yet a covered matrix.

## Dynamic observations

`validation.json` records 21 exact guard/output cases, 20 stable bracketed live
samples (five each for graphics/SM/memory/video), and 387 synthetic scenarios,
all passing with zero inconclusive samples. Each synthetic scenario queries
several types repeatedly and compares statuses, complete canary-protected
output buffers, command counts, domain inputs, and accumulated virtual delay.
The matrix covers all support masks 0..15, scale/frequency boundaries including
u32 maximum, all raw statuses 1..103 plus u32 maximum at each of the three
commands, and transient busy/retry statuses with differing failure counts.

Synthetic replies run only in owned children with a per-process preload shim.
They never change GPU clocks or settings. The fixture virtualizes sleep/time
while armed, so day-long busy retry behavior is tested without a real wait.
Other driver requests are passed through. Live observations use the actual
installed driver/kernel and a namespaced Rust library, without installation.

Three separately isolated initialized NULL-handle probes (types 0, 4 and
u32 maximum) terminated the original with SIGSEGV. Rust instead returns error2
without touching output. This intentional safe-handle behavior is recorded as
an explicit divergence, excluded from the passing exact-parity case count.
The original crash is consistent with the direct handle read at `0x75bde`.

## Remaining gaps

Alternate capability checks and backends, unsupported GPU families, vGPU/MIG,
hotplug/GPU-lost recovery, multi-device ordering, and concurrency/fork lifecycle
behavior remain unresolved. The suite does not claim all-state live equality:
clock values are sampled sequentially and only stable brackets qualify.
No max-clock, application-clock, locked-clock, clock-setting, or supported-clock
list APIs are implemented by this change. A finite synthetic matrix is not
proof of exhaustive behavior or a full driver replacement.
