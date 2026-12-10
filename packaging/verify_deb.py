#!/usr/bin/env python3
"""Check package layout, ownership, hashes, ABI and relocated demos without installing."""
import argparse
import ctypes
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[1]
PRIVATE = Path('usr/lib/x86_64-linux-gnu/nvidia-userspace-re/libnvidia_userspace_re.so')


def run(command, **kwargs):
    return subprocess.run(command, check=True, text=True, capture_output=True, **kwargs)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--package', type=Path, required=True)
    parser.add_argument('--outdir', type=Path, required=True, help='New directory for extracted files and reports')
    parser.add_argument('--with-live', action='store_true', help='Run GPU demo with actual NVIDIA device access')
    parser.add_argument('--with-regressions', action='store_true', help='Run full API comparisons on the packaged library')
    args = parser.parse_args()
    package = args.package.resolve(strict=True)
    args.outdir.mkdir()
    outdir = args.outdir.resolve()
    stage = outdir / 'root'
    run(['dpkg-deb', '--extract', str(package), str(stage)])
    control = outdir / 'control'
    run(['dpkg-deb', '--control', str(package), str(control)])
    archive = subprocess.run(['dpkg-deb', '--fsys-tarfile', str(package)], check=True, capture_output=True).stdout
    with tarfile.open(fileobj=io.BytesIO(archive), mode='r:') as tar:
        members = tar.getmembers()
        assert all(m.uid == 0 and m.gid == 0 for m in members), 'non-root package owner'
        assert all(m.isdir() or m.isfile() for m in members), 'unexpected archive entry type'
        assert all(not m.mode & 0o022 for m in members), 'group/world writable file'
        assert all(not m.mode & 0o6000 for m in members), 'setuid/setgid file'
    assert {p.name for p in control.iterdir()} == {'control', 'md5sums'}, 'unexpected maintainer scripts'
    for line in (control / 'md5sums').read_text().splitlines():
        expected, relative = line.split('  ', 1)
        assert hashlib.md5((stage / relative).read_bytes()).hexdigest() == expected, relative
    docs = stage / 'usr/share/doc/nvidia-userspace-re'
    info = json.loads((docs / 'build-info.json').read_text())
    library = stage / PRIVATE
    assert digest(library) == info['library_sha256']
    for relative, expected in info['files_sha256'].items():
        assert digest(stage / relative) == expected, relative
    expected_exports = json.loads((ROOT / 'evidence/reconstruction-manifest.json').read_text())
    expected = {entry['name'] for entry in expected_exports['reconstructed']} | set(expected_exports['extra_project_specific_exports'])
    actual = set()
    for line in run(['readelf', '--dyn-syms', '--wide', str(library)]).stdout.splitlines():
        fields = line.split()
        if len(fields) >= 8 and fields[3] == 'FUNC' and fields[4] == 'GLOBAL' and fields[6] != 'UND':
            actual.add(fields[7])
    assert actual == expected, (actual - expected, expected - actual)
    assert run(['dpkg-deb', '--field', str(package), 'Package']).stdout.strip() == 'nvidia-userspace-re'
    assert run(['dpkg-deb', '--field', str(package), 'Architecture']).stdout.strip() == 'amd64'
    assert run(['dpkg-deb', '--field', str(package), 'Depends']).stdout.strip() == info['depends']
    allowed = {'usr/bin/nvrs-query', 'usr/bin/nvrs-devices', str(PRIVATE),
               'usr/include/nvidia-userspace-re/nvidia_userspace_re.h',
               'usr/share/man/man1/nvrs-query.1.gz', 'usr/share/man/man1/nvrs-devices.1.gz',
               'usr/share/lintian/overrides/nvidia-userspace-re'}
    for path in stage.rglob('*'):
        if path.is_file():
            relative = str(path.relative_to(stage))
            assert relative in allowed or relative.startswith('usr/share/doc/nvidia-userspace-re/'), relative
    env = {k: v for k, v in os.environ.items() if k not in {'LD_LIBRARY_PATH', 'LD_PRELOAD'}}
    observations = {}
    for name in ['query', 'devices']:
        binary = stage / f'usr/bin/nvrs-{name}'
        dynamic = run(['readelf', '-d', str(binary)]).stdout
        assert '$ORIGIN/../lib/x86_64-linux-gnu/nvidia-userspace-re' in dynamic
        links = run(['ldd', str(binary)], env=env).stdout
        resolved = [Path(line.split('=>', 1)[1].rsplit(' (', 1)[0].strip()).resolve()
                    for line in links.splitlines() if line.strip().startswith('libnvidia_userspace_re.so =>')]
        assert resolved == [library.resolve()], links
        observations[name] = {'loader': links}
        if name == 'query' or args.with_live:
            observations[name]['output'] = run([str(binary)], env=env).stdout
    # Exercise the installed header against the extracted package, independent
    # of the source tree's include directory and original bin/ artifacts.
    header_query = outdir / 'header-query'
    run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror',
         str(docs / 'examples/query.c'), '-I', str(stage / 'usr/include/nvidia-userspace-re'),
         '-L', str(library.parent), '-lnvidia_userspace_re',
         '-Wl,-rpath,' + str(library.parent), '-o', str(header_query)])
    run([str(header_query)], env=env)
    # Load it by its packaged path too; the scalar API does not initialize GPUs.
    lib = ctypes.CDLL(str(library))
    lib.nvmlSystemGetNVMLVersion.argtypes = [ctypes.c_void_p, ctypes.c_uint32]
    lib.nvmlSystemGetNVMLVersion.restype = ctypes.c_int
    version = ctypes.create_string_buffer(64)
    assert lib.nvmlSystemGetNVMLVersion(version, len(version)) == 0
    assert version.value == b'13.595.99.02'
    if args.with_regressions:
        command = ['python3', str(ROOT / 'validation/run_all.py'), '--library', str(library),
                   '--outdir', str(outdir / 'api-regressions')]
        if args.with_live:
            command.append('--with-live')
        comparison = run(command)
        observations['api_regressions'] = comparison.stdout
    lintian = run(['lintian', '--fail-on', 'error,warning', '--tag-display-limit', '0', str(package)])
    report = {'status': 'passed', 'package': package.name, 'package_sha256': digest(package),
              'library_sha256': digest(library), 'source_commit': info['source_commit'],
              'source_dirty': info['source_dirty'], 'native_exports': len(actual) - 1,
              'checks': ['root ownership', 'safe permissions', 'payload allowlist', 'no maintainer scripts',
                         'all md5sums and build-info SHA256 hashes', f'all {len(actual)} C ABI exports',
                         'private library loader paths', 'extracted header and C example', 'scalar calls',
                         'Lintian with errors and warnings treated as failures'],
              'live_gpu_demo': args.with_live, 'api_regressions': args.with_regressions,
              'observations': observations, 'lintian': lintian.stdout + lintian.stderr,
              'installation': 'Extracted and run without installing or changing the host package database.'}
    (outdir / 'package-validation.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({key: report[key] for key in ['status', 'package', 'package_sha256', 'library_sha256', 'native_exports', 'live_gpu_demo', 'api_regressions']}, indent=2))


if __name__ == '__main__':
    main()
