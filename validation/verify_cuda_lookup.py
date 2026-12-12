#!/usr/bin/env python3
"""Compare both CUDA lookup ABIs for supported signatures, without cuInit."""
import ctypes as ct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ORIGINAL = Path("/usr/lib/x86_64-linux-gnu/libcuda.so.595.112.07")
CASES = {
    "cuStreamGetId": 12000,
    "cuCtxGetId": 12000,
    "cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags": 7000,
    "cuOccupancyMaxActiveBlocksPerMultiprocessor": 6050,
    "cuModuleGetGlobal_v2": 3020,
    "cuFuncSetAttribute": 9000,
    "cuMemGetAllocationGranularity": 10020,
    "cuMemAddressReserve": 10020,
    "cuMemAddressFree": 10020,
    "cuMemCreate": 10020,
    "cuMemRelease": 10020,
    "cuMemMap": 10020,
    "cuMemUnmap": 10020,
    "cuMemSetAccess": 10020,
    "cuDeviceGetPCIBusId": 4010,
    "cuMemGetInfo_v2": 3020,
    "cuStreamCreate": 2000,
    "cuStreamGetFlags": 5050,
    "cuStreamQuery": 2000,
    "cuStreamWaitEvent": 3020,
    "cuStreamSynchronize": 2000,
    "cuStreamDestroy_v2": 4000,
    "cuEventCreate": 2000,
    "cuEventDestroy_v2": 4000,
    "cuEventRecord": 2000,
    "cuEventQuery": 2000,
    "cuEventSynchronize": 2000,
    "cuMemcpyHtoDAsync_v2": 3020,
    "cuMemcpyDtoHAsync_v2": 3020,
    "cuMemcpyDtoDAsync_v2": 3020,
    "cuMemsetD8Async": 3020,
    "cuLibraryLoadData": 12000,
    "cuLibraryGetModule": 12000,
    "cuLibraryUnload": 12000,
    "cuModuleGetLoadingMode": 11070,
    "cuGetExportTable": 3000,
    "cuDevicePrimaryCtxRetain": 7000,
    "cuDevicePrimaryCtxRelease": 7000,
    "cuDevicePrimaryCtxRelease_v2": 11000,
    "cuCtxSetCurrent": 4000,
    "cuCtxGetCurrent": 4000,
    "cuCtxGetDevice": 2000,
    "cuCtxPushCurrent_v2": 4000,
    "cuCtxPopCurrent_v2": 4000,
    "cuDeviceGetName": 2000,
    "cuDeviceTotalMem_v2": 3020,
    "cuDeviceGetUuid": 9020,
    "cuDeviceGetUuid_v2": 11040,
    "cuDeviceGetAttribute": 2000,
    "cuLaunchKernel": 4000,
    "cuModuleLoad": 2000, "cuModuleUnload": 2000, "cuModuleGetFunction": 2000,
    "cuFuncGetAttribute": 2020,
    "cuInit": 2000, "cuDeviceGet": 2000, "cuDeviceGetCount": 2000,
    "cuDriverGetVersion": 2020, "cuGetErrorName": 6000, "cuGetErrorString": 6000,
    "cuCtxCreate_v2": 3020, "cuCtxDestroy_v2": 4000, "cuCtxSynchronize": 2000,
    "cuMemAlloc_v2": 3020, "cuMemFree_v2": 3020, "cuMemFreeHost": 2000,
    "cuMemHostAlloc": 2020, "cuMemHostGetDevicePointer_v2": 3020,
    "cuMemcpyHtoD_v2": 3020, "cuMemcpyDtoH_v2": 3020,
    "cuMemcpyDtoD_v2": 3020, "cuMemsetD8_v2": 3020,
    "cuGetProcAddress": 11030, "cuGetProcAddress_v2": 12000,
}


def probe(library, symbol, version, flags, variant, target):
    slot = ct.c_void_p(1)
    query = ct.c_int(55)
    args = [symbol.encode(), ct.byref(slot), version, ct.c_uint64(flags)]
    if variant == "legacy":
        status = library.cuGetProcAddress(*args)
    else:
        status = library.cuGetProcAddress_v2(*args, ct.byref(query) if variant == "v2" else None)
    address = slot.value
    if address not in (None, 1):
        if not target or address != ct.cast(getattr(library, target), ct.c_void_p).value:
            raise ValueError(f"{library._name}: wrong entry for {symbol} at version {version}")
        address = target
    return status, address, query.value


def main():
    vendor = ct.CDLL(str(ORIGINAL))
    native = ct.CDLL(str(ROOT / "target/cuda/libcuda.so.1"))
    comparisons = 0
    cases = []
    for entry, minimum in CASES.items():
        maximum = {"cuDevicePrimaryCtxRelease": 10999, "cuCtxGetDevice": 12999, "cuDeviceGetUuid": 11039, "cuCtxCreate_v2": 11039, "cuCtxSynchronize": 12999,
                   "cuGetProcAddress": 11999}.get(entry, 13020)
        symbol = entry.removesuffix("_v2")
        for version in sorted({0, minimum, maximum, 13021}):
            for flags in (0, 1, 4):
                cases.append((symbol, version, flags, entry))
    cases.extend((name, 12000, 0, None) for name in ("cuMemAlloc_v2", "cuUnknownForTest"))
    for case in cases:
        for variant in ("legacy", "v2", "optional"):
            symbol, version, flags, target = case
            outputs = [probe(lib, symbol, version, flags, variant, target) for lib in (vendor, native)]
            if outputs[0] != outputs[1]:
                raise SystemExit(f"Mismatch {case} {variant}: {outputs}")
            comparisons += 1
    print(f"{comparisons} lookup comparisons passed")

    # Every function the native build returns for the recorded runtime
    # requests must resolve to the same public ABI in the oracle.
    counts = [0, 0, 0]
    for line in (ROOT / "evidence/cuda/cudart.trace").read_text().splitlines():
        if not line.startswith("PROC2 "):
            continue
        _, name, version, flags = line.split()
        slot, query = ct.c_void_p(1), ct.c_int(55)
        status = native.cuGetProcAddress_v2(name.encode(), ct.byref(slot), int(version),
                                            ct.c_uint64(int(flags)), ct.byref(query))
        if status or query.value not in (0, 1, 2) or bool(slot.value) != (query.value == 0):
            raise SystemExit(f"Invalid native response for {line}")
        counts[query.value] += 1
        if slot.value:
            target = next((entry for entry in CASES
                           if ct.cast(getattr(native, entry), ct.c_void_p).value == slot.value), None)
            if probe(vendor, name, int(version), int(flags), "v2", target) != (0, target, 0):
                raise SystemExit(f"Wrong native ABI for {line}")
    if sum(counts) != 383:
        raise SystemExit("Incomplete cudart trace")
    print(f"cudart lookup: {counts[0]} matched, {counts[1]} missing, {counts[2]} unavailable")


if __name__ == "__main__":
    main()
