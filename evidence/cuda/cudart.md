# Shared CUDA 12.0 runtime lookup on 595.112.07

The [REA objdump result](rea-cuGetExportTable.json) has Evidence ID
`ev_b29b57c5e39f709e3d27510b5545cf8e3e4013d2a39c7174d8f8c7cdacb51e13`.
The exported cuGetExportTable wrapper at 0x3650c0 calls an indirect target
through 0x5740fd8 at 0x3650d4. Its code alone gives no table layout.

The [filtered GDB trace](cudart.trace) has SHA-256 Evidence ID
`ev_ef4cf07972c5983428b7e1c9615925ced48c61a0da9152c807d544abf4ae37be`.
The shared-cudart vectorAdd probe exited normally with the vendor library.
On x86-64 Linux the script reads the procedure name, version and flags at
entry, then the UUID bytes, return code and first 64-bit word for tables.
A first word above 4096 is recorded as `large` to omit potential addresses.

| UUID bytes in memory order | First word | Byte offsets with observed target hits |
|---|---:|---|
| 6bd5fb6c5bf4e74a8987d93912fd9df9 | 104 | 16 |
| a094798c2e742e7493f20800200c0a66 | 56 | 16, 48 |
| 42d85a8123f6cb478298f6e78a3aecdc | 24 | none seen |
| c693336e1121df11a8c368f355d89593 | large | 0 |
| d4082055bde6704b8d34ba123c66e1f2 | 24 | 8 (three times) |

All five calls returned zero. The bounded scan treats 24, 56 and 104 as
candidate byte lengths and checks only offset zero for the fourth table.
Breakpoints record execution at addresses found in libcuda. Other paths
could call the same addresses. The hits do not establish call signatures
or semantics. Trace caller arguments and output changes next.

The runtime made 383 cuGetProcAddress_v2 requests across 317 distinct names.
Replaying the requests against the native resolver produced 24 matching
function signatures, 354 missing names and five unavailable variants.
These counts include repeated names with distinct flags or versions.
Native vectorAdd exited 1 at cudaSetDevice(0) with “API call is not supported
in the installed CUDA driver”. The driver lacks private tables and runtime module loading
support. The optional bridge delegates both to NVIDIA.

## Reproduce

```sh
python3 validation/verify_cuda_runtime.py --build-only
unset LD_LIBRARY_PATH LD_PRELOAD
PYTHONPATH=validation python3 -c 'from verify_cuda_memory import preflight; preflight()' &&
  timeout -k 2s 30s gdb -nx -q -batch -x validation/cuda/cudart.gdb target/cuda/vectorAdd >target/cudart.log 2>&1
grep -E '^(PROC[12]|TABLE|ENTRY) ' target/cudart.log >target/cudart.trace
diff -u evidence/cuda/cudart.trace target/cudart.trace
validation/verify_cuda_loader.sh
```
