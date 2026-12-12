#!/usr/bin/env python3
"""Compare filtered CUDA0 backend tests under NVIDIA and the native Rust driver."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import subprocess

from verify_cuda_memory import ROOT, ORACLE, checked, preflight


def run(program, driver, op, pattern, trace):
    preflight()
    env = dict(os.environ, LD_LIBRARY_PATH=str(driver.parent), GGML_NO_BACKTRACE="1", GGML_CUDA_DISABLE_GRAPHS="1")
    env.pop("LD_PRELOAD", None)
    output = checked(["strace", "-f", "-s", "512", "-e", "trace=openat", "-o", trace,
                      program, "test", "-b", "CUDA0", "-o", op, "-p", pattern], env=env, hard_limit="5m")
    loaded = {Path(p).resolve() for p in re.findall(
        r'openat\([^,]+, "(/[^"]*/libcuda\.so[^"]*)", .*?\)\s+= \d+', trace.read_text())}
    if loaded != {driver.resolve()}:
        raise SystemExit(f"Unexpected CUDA libraries {loaded} for {driver}")
    clean = re.sub(rb"\x1b\[[0-9;]*m", b"", output)
    cases = [line.strip() for line in clean.splitlines() if line.strip().endswith(b"): OK")]
    total = re.findall(rb"(\d+)/(\d+) tests passed", clean)
    if (not cases or b"Backend CUDA0: OK" not in clean or len(total) != 1
            or any(int(n) != len(cases) for n in total[0])):
        raise SystemExit(f"Missing or inconsistent CUDA0 results for {driver}: {clean[-500:]!r}")
    skipped = [line.strip() for line in clean.splitlines() if b"not supported [CUDA0]" in line]
    return cases, skipped


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, required=True)
    parser.add_argument("--outdir", type=Path, required=True)
    parser.add_argument("--op", default="ADD")
    parser.add_argument("--pattern", default="^type=f32,")
    args = parser.parse_args()
    out = args.outdir.resolve()
    out.mkdir()
    program = (args.bin_dir / "test-backend-ops").resolve(strict=True)
    subprocess.run(["tools/build_cuda.sh"], cwd=ROOT, check=True)
    native = ROOT / "target/cuda/libcuda.so.1"
    if native.samefile(ORACLE):
        raise SystemExit("Candidate points to installed driver")
    expected = run(program, ORACLE, args.op, args.pattern, out / "vendor.trace")
    actual = run(program, native, args.op, args.pattern, out / "rust.trace")
    if actual != expected:
        raise SystemExit("CUDA0 case lists differ")
    cases, skipped = actual
    data = b"\n".join(cases) + b"\n"
    (out / "cases.txt").write_bytes(data)
    print(f"CUDA0 matched {len(cases)} cases, {len(skipped)} unsupported, SHA-256 {hashlib.sha256(data).hexdigest()}")


if __name__ == "__main__":
    main()
