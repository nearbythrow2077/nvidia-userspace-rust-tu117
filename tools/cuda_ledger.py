#!/usr/bin/env python3
"""Inventory the target libcuda against the default and vendor-interop builds."""
import argparse
import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
LEDGER = ROOT / "evidence/parity/cuda-ledger.md"
NATIVE = {"cuDriverGetVersion", "cuGetErrorName", "cuGetErrorString"}
FORWARDED = {
    "cuInit", "cuDeviceGet", "cuCtxCreate_v2", "cuCtxDestroy_v2",
    "cuModuleLoadDataEx", "cuModuleGetFunction", "cuModuleUnload",
    "cuDeviceGetAttribute", "cuMemAddressReserve", "cuMemAddressFree",
    "cuMemCreate", "cuMemRelease", "cuMemMap", "cuMemUnmap", "cuMemSetAccess",
    "cuMemGetAllocationGranularity", "cuGetProcAddress", "cuGetProcAddress_v2",
    "cuGetExportTable",
    "cuLinkCreate_v2", "cuLinkAddData_v2", "cuLinkComplete", "cuLinkDestroy",
}


def symbols(path):
    output = subprocess.check_output(["nm", "-D", "--defined-only", "-P", path], text=True)
    return {line.split()[0]: line.split()[1] for line in output.splitlines()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, default=Path("/usr/lib/x86_64-linux-gnu/libcuda.so.595.112.07"))
    parser.add_argument("--native", type=Path, default=ROOT / "target/release/libnvidia_userspace_re.so")
    parser.add_argument("--interop", type=Path, default=ROOT / "target/interop/release/libnvidia_userspace_re.so")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    oracle = symbols(args.original)
    for path, expected in [(args.native, NATIVE), (args.interop, NATIVE | FORWARDED)]:
        built = symbols(path)
        actual = {name for name in built if name in oracle or name.startswith("cu")}
        if actual != expected:
            parser.error(f"{path} has unexpected or absent CUDA symbols {sorted(actual ^ expected)}")
        for name in expected:
            if built[name] != "T" or oracle.get(name) != "T":
                parser.error(f"{name} is not a text symbol in both libraries")
    with args.original.open("rb") as file:
        digest = hashlib.file_digest(file, "sha256").hexdigest()
    lines = [
        "# CUDA export ledger", "",
        f"Reference `{args.original.name}` (amd64), SHA-256 `{digest}`.", "",
        f"{len(oracle)} dynamic definitions including debugger data. "
        f"{len(NATIVE)} NATIVE, {len(FORWARDED)} FORWARDED, "
        f"{len(oracle.keys() - NATIVE - FORWARDED)} MISSING.", "",
        "NATIVE covers the CPU metadata cases in [verify_cuda.py](../../validation/verify_cuda.py). "
        "FORWARDED requires the optional `vendor-interop` build and is absent by default. "
        "Calls through vendor-returned function pointers and tables also run in the vendor driver. "
        "MISSING includes internal Rust work without a validated CUDA ABI. "
        "The table excludes runtime lookup tables and hidden symbols.", "",
        "Regenerate with `python3 tools/cuda_ledger.py` after the two release builds "
        "described in the [README](../../README.md). The kind column uses GNU nm notation.", "",
        "| Export | Kind | Status |", "|---|---|---|",
    ]
    for name, kind in sorted(oracle.items()):
        status = "NATIVE" if name in NATIVE else "FORWARDED" if name in FORWARDED else "MISSING"
        lines.append(f"| `{name}` | {kind} | {status} |")
    content = "\n".join(lines) + "\n"
    if args.check:
        if LEDGER.read_text() != content:
            raise SystemExit("CUDA ledger is stale")
    else:
        LEDGER.write_text(content)


if __name__ == "__main__":
    main()
