# Ordinary RM control syscall failures

Target: installed amd64 `libnvidia-ml.so.595.99.02`, SHA-256
`770e9de75c14b07cce9718b214700b10e6d6866f7383101d6fe530352543b1de`.

Static evidence: `syscall-retry.asm` records the syscall helper at ELF VA
0x13c100. Failed ioctls retry immediately for errno4 (EINTR) and errno11
(EAGAIN); other failures return -1. `control-syscall-error.asm` records
0x13d7e0 converting this ordinary-control transport failure to RM89, which
maps to NVML17. These are disassembly observations, not execution traces.

`validation/rm_errno_fixture.c` intercepts only command0x20802068 in an owned
child after initialization. It fails the first two attempts with a selected
errno, then returns a synthetic P8 response. Other requests pass through.
No GPU configuration is changed. `validation/verify_rm_errno.py` compares
both performance-state APIs, statuses, complete output buffers and request
counts for 13 errnos. EINTR/EAGAIN succeed on attempt3; other tested errors
return17 after one request without modifying the caller buffer.

`before.json` records 24 mismatches in26 cases with the preceding library;
`after.json` records26 passing cases after the scoped transport correction.
Each report identifies its tested binary by hash. The integrated validation
suite reruns this probe on the final build.

Scope: ordinary RM controls with the32-byte control structure. Allocation,
freeing, device opening, special ioctl wrappers for arguments over4096 bytes,
and other syscall-failure paths remain independently unproved. Persistent
EAGAIN/EINTR can retry indefinitely as in the observed original; the fixture
bounds failures to two attempts and does not test indefinite real blocking.
