#!/usr/bin/env python3
"""Inventory the target libcuda against the default and vendor-interop builds."""
import argparse
import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
LEDGER = ROOT / "evidence/parity/cuda-ledger.md"
METADATA = {"cuDriverGetVersion", "cuGetErrorName", "cuGetErrorString"}
NATIVE = METADATA | {
    "cuMemcpy2DAsync_v2",
    "cuStreamGetId",
    "cuCtxGetId",
    "cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags",
    "cuOccupancyMaxActiveBlocksPerMultiprocessor",
    "cuModuleGetGlobal_v2",
    "cuFuncSetAttribute",
    "cuMemGetAllocationGranularity",
    "cuMemAddressReserve",
    "cuMemAddressFree",
    "cuMemCreate",
    "cuMemRelease",
    "cuMemMap",
    "cuMemUnmap",
    "cuMemSetAccess",
    "cuDeviceGetPCIBusId",
    "cuMemGetInfo_v2",
    "cuStreamCreate",
    "cuStreamGetFlags",
    "cuStreamQuery",
    "cuStreamWaitEvent",
    "cuStreamSynchronize",
    "cuStreamDestroy_v2",
    "cuEventCreate",
    "cuEventDestroy_v2",
    "cuEventRecord",
    "cuEventQuery",
    "cuEventSynchronize",
    "cuMemcpyHtoDAsync_v2",
    "cuMemcpyDtoHAsync_v2",
    "cuMemcpyDtoDAsync_v2",
    "cuMemsetD8Async",
    "cuLibraryLoadData",
    "cuLibraryGetModule",
    "cuLibraryUnload",
    "cuModuleGetLoadingMode",
    "cuGetExportTable",
    "cuDevicePrimaryCtxRetain",
    "cuDevicePrimaryCtxRelease",
    "cuDevicePrimaryCtxRelease_v2",
    "cuCtxSetCurrent",
    "cuCtxGetCurrent",
    "cuCtxGetDevice",
    "cuCtxPushCurrent_v2",
    "cuCtxPopCurrent_v2",
    "cuDeviceGetName",
    "cuDeviceTotalMem_v2",
    "cuDeviceGetUuid",
    "cuDeviceGetUuid_v2",
    "cuDeviceGetAttribute",
    "cuLaunchKernel",
    "cuModuleLoad", "cuModuleUnload", "cuModuleGetFunction", "cuFuncGetAttribute",
    "cuGetProcAddress", "cuGetProcAddress_v2",
    "cuInit", "cuDeviceGet", "cuDeviceGetCount", "cuCtxCreate_v2", "cuCtxDestroy_v2",
    "cuCtxSynchronize", "cuMemAlloc_v2", "cuMemFree_v2", "cuMemHostAlloc",
    "cuMemHostGetDevicePointer_v2", "cuMemFreeHost", "cuMemcpyHtoD_v2",
    "cuMemcpyDtoH_v2", "cuMemcpyDtoD_v2", "cuMemsetD8_v2",
}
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
    parser.add_argument("--native", type=Path, default=ROOT / "target/cuda/libcuda.so.1")
    parser.add_argument("--interop", type=Path, default=ROOT / "target/cuda-interop/libcuda.so.1")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    oracle = symbols(args.original)
    for path, expected in [(args.native, NATIVE), (args.interop, METADATA | FORWARDED)]:
        built = symbols(path)
        actual = set(built)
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
        f"Native build: {len(NATIVE)} NATIVE, 0 FORWARDED, {len(oracle) - len(NATIVE)} MISSING. "
        f"Interop build: {len(METADATA)} NATIVE, {len(FORWARDED)} FORWARDED, "
        f"{len(oracle.keys() - METADATA - FORWARDED)} MISSING.", "",
        "Scope covers [CPU metadata](../../validation/verify_cuda.py) and "
        "[TU117 memory, procedure and module lookup cases](../cuda/driver-abi.md). "
        "See [native launch](../cuda/compute.md) and [shared runtime](../cuda/tables.md) coverage. The two builds use separate context ownership. "
        "Calls through vendor-returned function pointers and tables also run in the vendor driver. "
        "MISSING includes internal Rust work without a validated CUDA ABI. "
        "The table excludes runtime lookup tables and hidden symbols.", "",
        "2026-12-12 14:57:47 IST — The native shared-memory opt-in test hit "
        "Xid 13 SKEDCHECK18_L1_CONFIG_TOO_SMALL on C5C0. The bounded wait "
        "returned CUDA error 702. The process exited and nvidia-smi reported "
        "an idle GPU with no clients. See [launch evidence](../cuda/compute.md).",
        "",
        "Regenerate with `python3 tools/cuda_ledger.py` after the two release builds "
        "described in the [README](../../README.md). The kind column uses GNU nm notation.", "",
        "| Export | Kind | Native build | Interop build |", "|---|---|---|---|",
    ]
    for name, kind in sorted(oracle.items()):
        native = "NATIVE" if name in NATIVE else "MISSING"
        interop = "NATIVE" if name in METADATA else "FORWARDED" if name in FORWARDED else "MISSING"
        lines.append(f"| `{name}` | {kind} | {native} | {interop} |")
    content = "\n".join(lines) + "\n"
    if args.check:
        if LEDGER.read_text() != content:
            raise SystemExit("CUDA ledger is stale")
    else:
        LEDGER.write_text(content)


if __name__ == "__main__":
    main()
