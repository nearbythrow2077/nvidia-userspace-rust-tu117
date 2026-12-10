#!/usr/bin/env python3
"""Compare ordinary RM ioctl failure translation and EINTR/EAGAIN retry behavior."""
import argparse
import ctypes as C
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from verify_nvml_performance import bind, handle, observe, ORIGINAL, EXPECTED, FUNCTIONS

ROOT = Path(__file__).resolve().parents[1]


def child(path):
    shim = C.CDLL(None)
    shim.nvrs_errno_configure.argtypes = [C.c_uint, C.c_int, C.c_uint]
    shim.nvrs_errno_configure.restype = None
    shim.nvrs_errno_calls.argtypes = []; shim.nvrs_errno_calls.restype = C.c_uint
    lib = bind(path); assert lib.nvmlInit_v2() == 0
    cases = []
    try:
        device = handle(lib)
        for name in FUNCTIONS:
            for number in [1, 2, 4, 5, 9, 11, 12, 13, 16, 19, 22, 25, 110]:
                shim.nvrs_errno_configure(1, number, 2)
                result = observe(lib, name, device)
                cases.append({'function': name, 'errno': number, 'result': result,
                              'requests': shim.nvrs_errno_calls()})
    finally:
        shim.nvrs_errno_configure(0, 0, 0); assert lib.nvmlShutdown() == 0
    print(json.dumps(cases))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--library', type=Path, required=True)
    p.add_argument('--out', type=Path)
    p.add_argument('--child', action='store_true')
    args = p.parse_args()
    if args.child: child(args.library); return
    if args.out is None or args.out.exists(): p.error('--out must be a new file')
    assert hashlib.sha256(ORIGINAL.read_bytes()).hexdigest() == EXPECTED
    source = ROOT / 'validation/rm_errno_fixture.c'; data = {}
    library = args.library.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix='nvrs-errno-') as tmp:
        shim = Path(tmp) / 'fixture.so'
        subprocess.run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-shared',
                        '-fPIC', str(source), '-o', str(shim)], check=True)
        env = {k: v for k, v in os.environ.items() if k not in ['LD_PRELOAD', 'LD_LIBRARY_PATH']}
        env['LD_PRELOAD'] = str(shim)
        for name, path in [('original', ORIGINAL), ('rust', library)]:
            result = subprocess.run([sys.executable, str(Path(__file__).resolve()), '--child',
                                     '--library', str(path)], env=env, capture_output=True, text=True, timeout=15)
            assert result.returncode == 0, (name, result.returncode, result.stderr)
            data[name] = json.loads(result.stdout)
    assert len(data['original']) == len(data['rust'])
    failures = [{'original': a, 'rust': b} for a, b in zip(data['original'], data['rust']) if a != b]
    report = {'status': 'failed' if failures else 'passed', 'case_count': len(data['original']),
              'failure_count': len(failures), 'failures': failures, 'cases': data,
              'library_sha256': hashlib.sha256(library.read_bytes()).hexdigest(),
              'original_sha256': EXPECTED, 'fixture_sha256': hashlib.sha256(source.read_bytes()).hexdigest(),
              'scope': 'Owned processes; synthetic failures only for performance control0x20802068; real initialization/attachment; no device-setting changes',
              'limits': ['Ordinary RM control errors only, not open/alloc/free/card-info or special-control paths',
                         'Finite transient EINTR/EAGAIN, not indefinitely failing syscalls or real device recovery']}
    with args.out.open('x') as output: output.write(json.dumps(report, indent=2) + '\n')
    print(json.dumps({k: report[k] for k in ['status', 'case_count', 'failure_count']}, indent=2))
    if failures: raise SystemExit(1)


if __name__ == '__main__': main()
