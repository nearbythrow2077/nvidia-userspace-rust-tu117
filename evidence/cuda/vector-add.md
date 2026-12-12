# SM75 vector addition (offline C3 work)

Evidence ID `ev_908ef23f2b70b4391009bb3d14ec9258b5ed2357c7980ff8421e2a0285d5e626`
identifies the cubin by SHA-256. The input is [vector_add.ptx](../../validation/cuda/vector_add.ptx).
The installed ptxas is CUDA 12.0 V12.0.140.

```sh
ptxas -arch=sm_75 -O3 validation/cuda/vector_add.ptx -o target/vector_add.cubin
sha256sum target/vector_add.cubin
cuobjdump -elf target/vector_add.cubin
readelf -x .nv.info.vector_add target/vector_add.cubin
cuobjdump -sass target/vector_add.cubin
cargo test --offline --locked cubin -- --include-ignored
```

The ELF dump reports SM75, 12 registers, 0x100 bytes of code and 0x17c bytes
in constant bank zero. EIATTR_PARAM_CBANK gives base 0x160 and length 0x1c.
EIATTR_KPARAM_INFO appears in reverse ordinal order. Its final words are
0x21f000 for the three eight-byte pointers and 0x11f000 for the four-byte
count. SASS references c[0x0] at 0x160, 0x168, 0x170 and 0x178. The parser
accepts these two scalar forms. The test assembles the PTX through the Rust
helper and checks the argument overlay, truncations and architecture guard.

This only prepares the parameter region. SASS also reads offsets 0 and 0x28.
The launch state, local memory, QMD and GPU results remain unverified. Use
the same cubin bytes in both drivers once submission is available.

## Live vendor reference

```sh
python3 validation/verify_cuda_vector.py --outdir "target/vector-$(date +%s)"
```

The [vendor run](vector-reference.json) loaded that same cubin, launched three
blocks of 32 threads and checked 65 floats against a CPU sum. Evidence ID
`ev_ee494559b45af2642768316c83ce1dbadb6606bc0db69ca497d3ddb66db741a1`
identifies the resulting 260 bytes. A second owned-process run read the
first channel's PUT before and after the synchronized launch and dumped the
new command entry from its CPU-mapped pushbuffer. The output hash matched.
[Command trace](vector-launch.trace) evidence ID
`ev_e16c6dfef1254b2c5a821cacb4e835cc55ee6225a5ab201037b5e0b123f74b25`
is its SHA-256.

PUT advanced from 107 to 108. The 212-word entry contains a 0x160-byte
constant upload beginning with block and grid dimensions, then a 0x1c-byte
upload containing the three device pointers and count at offset 0x160.
The trace also contains the 0x204220c6 packet. Its descriptor and the
surrounding process-specific addresses must be decoded before native launch.
Do not replay captured addresses. The optional `--native-dir target/cuda`
comparison passed the [native single and repeated grid tests](compute.md). The native
[file loading and lookup test](driver-abi.md) exercises both PTX and cubin.
