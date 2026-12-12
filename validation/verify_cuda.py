#!/usr/bin/env python3
"""Differential CPU-only CUDA metadata ABI verification; never calls cuInit."""
import argparse
import ctypes
import hashlib
import json
from pathlib import Path
import random


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--library', type=Path, required=True, help='Path to the built Rust cdylib')
    parser.add_argument('--original', type=Path, default=Path('/usr/lib/x86_64-linux-gnu/libcuda.so.595.99.02'))
    parser.add_argument('--out', type=Path)
    args = parser.parse_args()
    capture = json.loads((Path(__file__).resolve().parents[1] / 'evidence/cuda/capture.json').read_text())
    original_digest = hashlib.file_digest(args.original.open('rb'), 'sha256').hexdigest()
    # The corpus includes the captured 595.99.02 codes. Compare both builds
    # directly through public functions, without reusing private offsets.
    tu117_digest = 'db145da485aa101c8a99c8304825703540c8ee94ae4548a230dc8d45402523d9'
    if original_digest not in (capture['source_sha256'], tu117_digest):
        raise SystemExit('Original library differs from the reviewed builds; recapture and review before verification.')
    original = ctypes.CDLL(str(args.original.resolve()))
    rewritten = ctypes.CDLL(str(args.library.resolve()))
    random_generator = random.Random(0x5959902)
    codes = set(range(-4096, 65536)) | set(capture['declared_header_error_codes'])
    codes.update([-2147483648, 2147483647])
    codes.update(random_generator.randint(-2147483648, 2147483647) for _ in range(10000))
    failures = []
    comparisons = 0
    known = {x['code'] for x in capture['entries']}
    for name in ['cuGetErrorName', 'cuGetErrorString']:
        a, b = getattr(original, name), getattr(rewritten, name)
        for function in [a, b]:
            function.argtypes = [ctypes.c_int, ctypes.POINTER(ctypes.c_char_p)]
            function.restype = ctypes.c_int
        for code in sorted(codes):
            first, second = ctypes.c_char_p(b'sentinel A'), ctypes.c_char_p(b'sentinel B')
            ra, rb = a(code, ctypes.byref(first)), b(code, ctypes.byref(second))
            comparisons += 1
            if (ra, first.value) != (rb, second.value):
                failures.append({'function': name, 'code': code, 'original_result': ra, 'rust_result': rb,
                                 'original_output': repr(first.value), 'rust_output': repr(second.value)})
        for code in sorted(known | {-2147483648, -1, 1000, 65536, 2147483647}):
            ra, rb = a(code, None), b(code, None)
            comparisons += 1
            if ra != rb:
                failures.append({'function': name, 'code': code, 'output': 'NULL', 'original_result': ra, 'rust_result': rb})
    a, b = original.cuDriverGetVersion, rewritten.cuDriverGetVersion
    for function in [a, b]:
        function.argtypes = [ctypes.POINTER(ctypes.c_int)]
        function.restype = ctypes.c_int
    # Different sentinels prove both libraries actually write the result.
    va, vb = ctypes.c_int(-111), ctypes.c_int(-222)
    ra, rb = a(ctypes.byref(va)), b(ctypes.byref(vb))
    comparisons += 1
    if (ra, va.value) != (rb, vb.value):
        failures.append({'function': 'cuDriverGetVersion', 'original': [ra, va.value], 'rust': [rb, vb.value]})
    ra, rb = a(None), b(None)
    comparisons += 1
    if ra != rb:
        failures.append({'function': 'cuDriverGetVersion', 'output': 'NULL', 'original': ra, 'rust': rb})
    report = {'original': str(args.original.resolve()), 'original_sha256': original_digest,
              'rust_library': str(args.library.resolve()),
              'rust_sha256': hashlib.file_digest(args.library.open('rb'), 'sha256').hexdigest(),
              'distinct_error_codes_tested': len(codes), 'known_codes': len(known),
              'api_comparisons': comparisons, 'failure_count': len(failures), 'failures': failures,
              'driver_interface_version': vb.value,
              'scope': 'Unhooked process state; return codes, output string bytes, cleared unknown outputs and null arguments.',
              'limitations': ['No cuInit, teardown or instrumentation/interposition hooks exercised.',
                              'No GPU operation, device enumeration, context creation or firmware operation performed.',
                              'Arbitrary invalid non-null pointers are outside the ABI contract and were not tested.']}
    text = json.dumps(report, indent=2) + '\n'
    if args.out:
        args.out.write_text(text)
    print(text)
    raise SystemExit(1 if failures else 0)


if __name__ == '__main__':
    main()
