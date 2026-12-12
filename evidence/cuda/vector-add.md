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
