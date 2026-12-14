#!/usr/bin/env python3
"""Build the isolated amd64 Debian package without root or network access."""
import argparse
from datetime import datetime, timezone
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = 'nvidia-userspace-re'
MAINTAINER = 'nearbythrow2077 <158324986+nearbythrow2077@users.noreply.github.com>'
DESCRIPTION = '''Experimental NVIDIA userspace reconstruction in Rust
 Selected NVIDIA 595.99.02 userspace API routines, including read-only
 NVML initialization, enumeration, identity, memory, telemetry and
 process-name queries.
 Includes an independent direct-kernel backend, C header and demos.
 This partial implementation does not provide graphics rendering,
 CUDA execution or video encoding.
 Device queries require NVIDIA kernel driver 595.99.02 or 595.112.07.
 The library is installed in a private directory with its own name.'''


def run(command, **kwargs):
    return subprocess.run(command, check=True, text=True, **kwargs)


def output(command, **kwargs):
    return run(command, capture_output=True, **kwargs).stdout.strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def compress(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(gzip.compress(data, mtime=0))
    path.chmod(0o644)


def install(source, destination, mode=0o644):
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)
    destination.chmod(mode)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--outdir', type=Path, help='Default: dist/<upstream-version>')
    parser.add_argument('--target-dir', type=Path, default=ROOT / 'target/debian')
    parser.add_argument('--allow-dirty', action='store_true', help='For local packaging development only')
    args = parser.parse_args()
    for command in ['cargo', 'rustc', 'cc', 'strip', 'dpkg', 'dpkg-deb', 'dpkg-shlibdeps', 'dpkg-architecture', 'git']:
        if not shutil.which(command):
            parser.error(f'required build tool not found: {command}')
    if output(['dpkg', '--print-architecture']) != 'amd64':
        parser.error('only the validated Linux amd64 ABI is packaged')
    if output(['dpkg-architecture', '-qDEB_HOST_MULTIARCH']) != 'x86_64-linux-gnu':
        parser.error('unsupported host multiarch tuple')
    dirty = bool(output(['git', 'status', '--porcelain', '--untracked-files=normal'], cwd=ROOT))
    if dirty and not args.allow_dirty:
        parser.error('commit source changes first, or use --allow-dirty for a local test build')
    upstream = tomllib.loads((ROOT / 'Cargo.toml').read_text())['package']['version']
    version = upstream + '-1'
    count = json.loads((ROOT / 'evidence/reconstruction-manifest.json').read_text())['native_export_count']
    outdir = (args.outdir or ROOT / 'dist' / upstream).resolve()
    outdir.mkdir(parents=True, exist_ok=True)
    package = outdir / f'{PACKAGE}_{version}_amd64.deb'
    if package.exists():
        parser.error(f'refusing to replace {package}')
    commit = output(['git', 'rev-parse', 'HEAD'], cwd=ROOT)
    epoch = int(os.environ.get('SOURCE_DATE_EPOCH', output(['git', 'show', '-s', '--format=%ct', 'HEAD'], cwd=ROOT)))
    env = dict(os.environ, SOURCE_DATE_EPOCH=str(epoch))
    target = args.target_dir.resolve()
    run(['cargo', 'build', '--release', '--locked', '--offline', '--target-dir', str(target)], cwd=ROOT, env=env)
    source_library = target / 'release/libnvidia_userspace_re.so'
    with tempfile.TemporaryDirectory(prefix='nvrs-deb-') as directory:
        work = Path(directory)
        stage = work / PACKAGE
        private = stage / 'usr/lib/x86_64-linux-gnu' / PACKAGE
        library = private / 'libnvidia_userspace_re.so'
        install(source_library, library)
        for name in ['query', 'devices']:
            destination = stage / f'usr/bin/nvrs-{name}'
            destination.parent.mkdir(parents=True, exist_ok=True)
            run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror',
                 '-Wl,-z,relro,-z,now', f'examples/{name}.c', '-I', 'include',
                 '-L', str(private), '-lnvidia_userspace_re',
                 '-Wl,-rpath,$ORIGIN/../lib/x86_64-linux-gnu/nvidia-userspace-re',
                 '-o', str(destination)], cwd=ROOT, env=env)
            destination.chmod(0o755)
        run(['strip', '--strip-unneeded', str(library),
             str(stage / 'usr/bin/nvrs-query'), str(stage / 'usr/bin/nvrs-devices')])
        install(ROOT / 'include/nvidia_userspace_re.h', stage / 'usr/include/nvidia-userspace-re/nvidia_userspace_re.h')
        install(ROOT / 'packaging/lintian-overrides', stage / f'usr/share/lintian/overrides/{PACKAGE}')
        docs = stage / f'usr/share/doc/{PACKAGE}'
        compress(docs / 'README.md.gz', (ROOT / 'README.md').read_bytes())
        copyright_text = (ROOT / 'LICENSE').read_text() + '\n\nPublic UAPI compatibility declarations:\n\n' + (ROOT / 'evidence/device-backend/NVIDIA-UAPI-NOTICE.txt').read_text()
        copyright_text += '\n\nPublic RM UAPI declarations:\n\n' + (ROOT / 'evidence/rm-backend/NVIDIA-RM-UAPI-NOTICE.txt').read_text()
        docs.mkdir(parents=True, exist_ok=True)
        (docs / 'copyright').write_text(copyright_text)
        date = datetime.fromtimestamp(epoch, timezone.utc).strftime('%a, %d %b %Y %H:%M:%S +0000')
        changelog = f'''{PACKAGE} ({version}) unstable; urgency=medium

  * Package the {count}-export Rust reconstruction and scoped NVML backend.
  * Include isolated library, header, demos, licenses and build metadata.

 -- {MAINTAINER}  {date}
'''
        compress(docs / 'changelog.Debian.gz', changelog.encode())
        for name in ['query', 'devices']:
            install(ROOT / f'examples/{name}.c', docs / f'examples/{name}.c')
            manual = (ROOT / f'packaging/nvrs-{name}.1').read_text().replace('nvidia-userspace-re 0.1.0', 'nvidia-userspace-re ' + upstream)
            compress(stage / f'usr/share/man/man1/nvrs-{name}.1.gz', manual.encode())
        # The demos depend only on this private library and libc. Their startup
        # code also requires glibc 2.34; dpkg-shlibdeps inspects the Rust library
        # for its exact libc/libgcc symbol dependencies. No NVIDIA library is a
        # package dependency or included in the archive.
        debian = work / 'debian'
        debian.mkdir()
        (debian / 'control').write_text(f'Source: {PACKAGE}\n\nPackage: {PACKAGE}\nArchitecture: amd64\nDescription: {DESCRIPTION}\n')
        substvars = output(['dpkg-shlibdeps', '-O', '-e' + str(library)], cwd=work)
        depends = next(line.split('=', 1)[1] for line in substvars.splitlines() if line.startswith('shlibs:Depends='))
        assert 'libc6 (>= 2.34)' in depends or any(f'libc6 (>= 2.{v})' in depends for v in range(35, 100)), depends
        build_info = {
            'package': PACKAGE, 'version': version, 'architecture': 'amd64',
            'source_commit': commit, 'source_dirty': dirty, 'source_date_epoch': epoch,
            'rustc': output(['rustc', '--version']), 'cc': output(['cc', '-dumpfullversion']),
            'depends': depends, 'library_sha256': digest(library),
            'unstripped_library_sha256': digest(source_library),
            'files_sha256': {str(p.relative_to(stage)): digest(p) for p in sorted(stage.rglob('*')) if p.is_file()},
        }
        (docs / 'build-info.json').write_text(json.dumps(build_info, indent=2) + '\n')
        control = stage / 'DEBIAN'
        control.mkdir()
        installed_size = sum(p.stat().st_size for p in stage.rglob('*') if p.is_file())
        (control / 'control').write_text(f'''Package: {PACKAGE}
Version: {version}
Section: utils
Priority: optional
Architecture: amd64
Maintainer: {MAINTAINER}
Installed-Size: {(installed_size + 1023) // 1024}
Depends: {depends}
Homepage: https://github.com/nearbythrow2077/nvidia-userspace-rust-tu117
Description: {DESCRIPTION}
''')
        sums = []
        for path in sorted(stage.rglob('*')):
            if path.is_file() and control not in path.parents:
                sums.append(f'{hashlib.md5(path.read_bytes()).hexdigest()}  {path.relative_to(stage)}\n')
        (control / 'md5sums').write_text(''.join(sums))
        for path in stage.rglob('*'):
            if path.is_dir():
                path.chmod(0o755)
            elif path.parent != stage / 'usr/bin':
                path.chmod(0o644)
            os.utime(path, (epoch, epoch))
        stage.chmod(0o755)
        os.utime(stage, (epoch, epoch))
        run(['dpkg-deb', '--root-owner-group', '-Zxz', '--build', str(stage), str(package)], env=env)
    checksum = outdir / 'SHA256SUMS'
    checksum.write_text(f'{digest(package)}  {package.name}\n')
    info = outdir / 'build-info.json'
    info.write_text(json.dumps(dict(build_info, deb_sha256=digest(package)), indent=2) + '\n')
    print(json.dumps({'package': str(package), 'sha256': digest(package), 'depends': depends}, indent=2))


if __name__ == '__main__':
    main()
