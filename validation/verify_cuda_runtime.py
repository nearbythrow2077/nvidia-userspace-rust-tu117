#!/usr/bin/env python3
"""Build tiny shared-cudart SM75 programs and compare output with the vendor."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

from verify_cuda_memory import ROOT, ORACLE, checked, preflight


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build-only", action="store_true")
    parser.add_argument("--vendor-interop", action="store_true",
                        help="Test the temporary forwarded build separately from native acceptance")
    parser.add_argument("--host-compiler", default="g++-12")
    args = parser.parse_args()
    build = "cuda-interop" if args.vendor_interop else "cuda"
    flags = ["--vendor-interop"] if args.vendor_interop else []
    subprocess.run(["tools/build_cuda.sh", *flags], cwd=ROOT, check=True)
    out = ROOT / "target" / build
    samples = []
    for name, options in [("vectorAdd", []), ("matrixMul", ["-DMATRIX_MUL"]),
                          ("aggregate", []), ("shared", []), ("globals", []), ("blas", ["-lcublas"])]:
        binary = out / name
        source = "runtime" if name in ("vectorAdd", "matrixMul") else name
        subprocess.run(["nvcc", "-ccbin", args.host_compiler, "--cudart", "shared",
                        "-arch=sm_75", f"validation/cuda/{source}.cu", *options,
                        "-o", binary], cwd=ROOT, check=True)
        if b"libcudart.so." not in checked(["readelf", "-d", binary]):
            raise SystemExit(f"{name} lacks a dynamic CUDA runtime dependency")
        samples.append(binary)
        print(f"Built {binary} with shared cudart", flush=True)
    if args.build_only:
        return

    env = {k: v for k, v in os.environ.items() if k not in ("LD_LIBRARY_PATH", "LD_PRELOAD")}
    report = {"build": build, "samples": {}}
    for binary in samples:
        outputs = []
        for label, directory in [("vendor", ORACLE.parent), (build, out)]:
            preflight()
            trace = binary.with_suffix(f".{label}.trace")
            output = checked(["strace", "-f", "-s", "4096", "-e", "trace=openat", "-o", trace,
                              "-E", f"LD_LIBRARY_PATH={directory}", binary], env=env)
            loaded = []
            for line in trace.read_text().splitlines():
                if '"/' in line and "libcuda.so." in line and " = -1" not in line:
                    path = Path(line.split('"')[1])
                    if path.name.startswith("libcuda.so."):
                        loaded.append(path.resolve())
            expected = ORACLE if label == "vendor" else (out / "libcuda.so.1").resolve()
            required = {expected, ORACLE} if label == "cuda-interop" else {expected}
            if set(loaded) != required:
                raise SystemExit(f"Unexpected driver selection for {label}: {loaded}")
            if not output:
                raise SystemExit(f"No output from {binary.name}")
            outputs.append(output)
        if outputs[0] != outputs[1]:
            raise SystemExit(f"Different {binary.name} outputs")
        report["samples"][binary.name] = {
            "output_sha256": hashlib.sha256(outputs[0]).hexdigest(),
            "lines": len(outputs[0].splitlines()),
        }
        print(f"{binary.name} matched vendor ({build})")
    report["driver_sha256"] = hashlib.sha256((out / "libcuda.so.1").read_bytes()).hexdigest()
    (out / "runtime.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
