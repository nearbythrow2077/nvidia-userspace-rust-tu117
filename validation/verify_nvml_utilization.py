#!/usr/bin/env python3
"""Compare utilization output, guards and synthetic ordinary-RM reply policy."""
import argparse
import ctypes as C
import hashlib
import json
import os
import resource
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
ORIGINAL = Path('/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02')
EXPECTED = '770e9de75c14b07cce9718b214700b10e6d6866f7383101d6fe530352543b1de'

def bind(path):
    lib = C.CDLL(str(path))
    for name in ['nvmlInit_v2', 'nvmlShutdown']:
        f = getattr(lib, name); f.argtypes = []; f.restype = C.c_int
    lib.nvmlDeviceGetHandleByIndex_v2.argtypes = [C.c_uint, C.POINTER(C.c_void_p)]
    lib.nvmlDeviceGetHandleByIndex_v2.restype = C.c_int
    lib.nvmlDeviceGetUtilizationRates.argtypes = [C.c_void_p, C.c_void_p]
    lib.nvmlDeviceGetUtilizationRates.restype = C.c_int
    return lib

def handle(lib):
    h = C.c_void_p()
    assert lib.nvmlDeviceGetHandleByIndex_v2(0, C.byref(h)) == 0
    return h

def observe(lib, h, null=False):
    data = (C.c_ubyte * 40)(*([0xa5] * 40)); before = bytes(data)
    status = lib.nvmlDeviceGetUtilizationRates(h, None if null else C.byref(data, 16))
    after = bytes(data)
    assert after[:16] == before[:16] and after[24:] == before[24:], 'write exceeds eight-byte ABI'
    return {'status': status, 'output_hex': after.hex(),
            'gpu': int.from_bytes(after[16:20], 'little'),
            'memory': int.from_bytes(after[20:24], 'little')}

def fixture_child(path):
    shim = C.CDLL(None)
    shim.nvrs_util_reply.argtypes = [C.c_uint32] * 7; shim.nvrs_util_reply.restype = None
    for name in ['nvrs_util_calls', 'nvrs_util_bad']:
        getattr(shim, name).argtypes = []; getattr(shim, name).restype = C.c_uint32
    shim.nvrs_util_virtual_ns.argtypes = []; shim.nvrs_util_virtual_ns.restype = C.c_uint64
    shim.nvrs_util_domains.argtypes = [C.c_uint32] * 4; shim.nvrs_util_domains.restype = None
    shim.nvrs_util_domain_observation.argtypes = [C.c_uint32]; shim.nvrs_util_domain_observation.restype = C.c_uint32
    lib = bind(path); assert lib.nvmlInit_v2() == 0
    rows = []
    try:
        h = handle(lib)
        assert observe(lib, h)['status'] == 0  # Populate real device domain cache.
        maximum = 0xffffffff
        cases = [(0, gpu, memory, 2, 1, maximum)
                 for gpu in [0, 1, 99, 100, 101, maximum]
                 for memory in [0, 1, 99, 100, 101, maximum]]
        cases += [(0, 37, 63, count, mask, maximum)
                  for count in [0, 1, 3, maximum] for mask in [0, 16, maximum]]
        cases += [(raw, 37, 63, 2, 1, maximum) for raw in range(1, 104)]
        cases += [(maximum, 37, 63, 2, 1, maximum)]
        cases += [(raw, 37, 63, 2, 1, retries) for raw in [3, 102] for retries in [1, 2, 3, 45, 100]]
        for raw, gpu, memory, count, mask, retries in cases:
            shim.nvrs_util_reply(1, raw, gpu, memory, count, mask, retries)
            result = observe(lib, h)
            row = {'case': [raw, gpu, memory, count, mask, retries], 'result': result,
                   'calls': shim.nvrs_util_calls(), 'bad_request': shim.nvrs_util_bad(),
                   'virtual_ns': shim.nvrs_util_virtual_ns()}
            rows.append(row)
            assert row['calls'] >= 1 and row['bad_request'] == 0, row
    finally:
        shim.nvrs_util_reply(0, 0, 0, 0, 0, 0, 0)
        assert lib.nvmlShutdown() == 0
    domain_cases = [(support, 0xffffffff, 0) for support in range(16)]
    domain_cases += [(15, domain, raw) for domain in [0, 1, 2, 4, 8] for raw in [31, 86, 89, 101]]
    for support, domain, raw in domain_cases:
        assert lib.nvmlInit_v2() == 0
        try:
            h = handle(lib)
            shim.nvrs_util_reply(1, 0, 37, 63, 0xffffffff, 0xffffffff, 0xffffffff)
            shim.nvrs_util_domains(1, support, domain, raw)
            observations = [observe(lib, h) for _ in range(2)]
            row = {'domain_case': [support, domain, raw], 'results': observations,
                   'calls': shim.nvrs_util_calls(), 'bad_request': shim.nvrs_util_bad(),
                   'discovery': [shim.nvrs_util_domain_observation(i) for i in range(21)]}
            rows.append(row)
            assert row['bad_request'] == 0, row
        finally:
            shim.nvrs_util_domains(0, 0, 0, 0)
            shim.nvrs_util_reply(0, 0, 0, 0, 0, 0, 0)
            assert lib.nvmlShutdown() == 0
    print(json.dumps(rows))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--library', type=Path, required=True)
    parser.add_argument('--out', type=Path)
    parser.add_argument('--fixture-child', action='store_true')
    parser.add_argument('--invalid-child', choices=['null-handle', 'null-both'])
    args = parser.parse_args()
    if args.fixture_child:
        fixture_child(args.library); return
    if args.invalid_child:
        resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
        lib = bind(args.library); assert lib.nvmlInit_v2() == 0
        print(json.dumps(observe(lib, None, args.invalid_child == 'null-both')), flush=True)
        assert lib.nvmlShutdown() == 0
        return
    if args.out is None or args.out.exists(): parser.error('--out must be a new report file')
    assert hashlib.sha256(ORIGINAL.read_bytes()).hexdigest() == EXPECTED
    path = args.library.resolve(strict=True)
    old, new = bind(ORIGINAL), bind(path)
    exact, live, failures = [], [], []
    def same(case, ho, hn, null, status):
        a, b = observe(old, ho, null), observe(new, hn, null)
        row = {'case': case, 'original': a, 'rust': b}; exact.append(row)
        if a != b or a['status'] != status: failures.append(row)
    for h in [None, C.c_void_p(1)]:
        for null in [False, True]: same('preinit', h, h, null, 1)
    assert old.nvmlInit_v2() == 0
    initialized = False
    try:
        assert new.nvmlInit_v2() == 0; initialized = True
        ho, hn = handle(old), handle(new)
        same('null-output', ho, hn, True, 2)
        for _ in range(10):
            row = {'original_before': observe(old, ho), 'rust': observe(new, hn),
                   'original_after': observe(old, ho)}
            live.append(row)
            if any(x['status'] or x['gpu'] > 100 or x['memory'] > 100 for x in row.values()):
                failures.append(row)
    finally:
        if initialized: assert new.nvmlShutdown() == 0
        assert old.nvmlShutdown() == 0
    same('after-shutdown', ho, hn, False, 1)
    invalid = []
    for case in ['null-handle', 'null-both']:
        row = {'case': case}
        for label, library in [('original', ORIGINAL), ('rust', path)]:
            result = subprocess.run([sys.executable, str(Path(__file__).resolve()), '--invalid-child', case,
                                     '--library', str(library)], capture_output=True, text=True, timeout=30)
            row[label] = {'returncode': result.returncode, 'observation': json.loads(result.stdout) if result.stdout else None}
        assert row['original']['returncode'] == -11, row
        assert row['rust']['returncode'] == 0 and row['rust']['observation']['status'] == 2, row
        invalid.append(row)
    synthetic = {}
    source = ROOT / 'validation/utilization_reply_fixture.c'
    with tempfile.TemporaryDirectory(prefix='nvrs-utilization-') as temporary:
        shim = Path(temporary) / 'fixture.so'
        subprocess.run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-shared',
                        '-fPIC', str(source), '-o', str(shim)], check=True)
        env = {k: v for k, v in os.environ.items() if k not in ['LD_PRELOAD', 'LD_LIBRARY_PATH']}
        env['LD_PRELOAD'] = str(shim)
        for label, library in [('original', ORIGINAL), ('rust', path)]:
            result = subprocess.run([sys.executable, str(Path(__file__).resolve()), '--fixture-child',
                                     '--library', str(library)], env=env, capture_output=True, text=True, timeout=30)
            assert result.returncode == 0, (label, result.stderr, result.returncode)
            synthetic[label] = json.loads(result.stdout)
    assert len(synthetic['original']) == len(synthetic['rust'])
    for a, b in zip(synthetic['original'], synthetic['rust']):
        if a != b: failures.append({'original': a, 'rust': b})
    report = {'status': 'failed' if failures else 'passed', 'exact_case_count': len(exact),
              'live_sample_count': len(live), 'synthetic_case_count': len(synthetic['original']),
              'failure_count': len(failures), 'failures': failures, 'exact_cases': exact,
              'live_samples': live, 'synthetic_cases': synthetic, 'original_sha256': EXPECTED,
              'library_sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
              'fixture_sha256': hashlib.sha256(source.read_bytes()).hexdigest(),
              'safe_invalid_handle_divergence': invalid,
              'limits': ['Single physical GTX1650Ti ordinary RM path; alternate backends and capability branches not covered',
                         'Synthetic replies virtualize retry time and never reach the kernel',
                         'Sequential utilization samples are range-checked, not claimed equal or simultaneous',
                         'Synthetic discovery varies API-domain support and failures; fixture maps graphics/memory masks to 1 and 16']}
    with args.out.open('x') as out: out.write(json.dumps(report, indent=2) + '\n')
    print(json.dumps({k: report[k] for k in ['status', 'exact_case_count', 'live_sample_count',
                                         'synthetic_case_count', 'failure_count']}, indent=2))
    if failures: raise SystemExit(1)

if __name__ == '__main__': main()
