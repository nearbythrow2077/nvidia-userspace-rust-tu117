#!/usr/bin/env python3
"""Build an evidence-linked ABI gap ledger; symbol coverage is not behavioral parity.

Reads the saved static inventory and reconstruction manifest without loading
vendor libraries. Export indices always refer to the digest-bound input JSON.
Repeated names, architecture variants and same-address groups remain distinct.
"""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FUNCTION_KINDS = {'STT_FUNC', 'STT_GNU_IFUNC', 'STT_LOOS'}


def subsystem(path):
    name = Path(path).name
    if name.startswith('libnvidia-ml.'):
        return 'nvml'
    if name.startswith('libnvidia-tls.'):
        return 'tls'
    if name.startswith(('libnvcuvid.', 'libnvidia-encode.', 'libnvidia-opticalflow.', 'libvdpau_nvidia.', 'libnvidia-fbc.')):
        return 'video_capture_optical_flow'
    if name.startswith(('libcuda.', 'libcudadebugger.', 'libnvidia-nvvm', 'libnvidia-ptxjitcompiler.', 'libnvidia-tileiras.')):
        return 'cuda_compiler_debugger'
    if name.startswith(('libnvidia-opencl.',)):
        return 'opencl'
    if name.startswith(('libEGL', 'libGLES', 'libGLX', 'libglxserver', 'nvidia_drv.',
                        'libnvidia-egl', 'libnvidia-gl', 'libnvidia-vksc', 'libnvidia-present.')):
        return 'rendering_display_vulkan'
    if name.startswith(('libnvoptix.', 'libnvidia-rtcore.', 'libnvidia-ngx.')):
        return 'ray_tracing_ngx'
    return 'platform_support'


def build_report(inventory, manifest):
    mapping = {}
    for index, entry in enumerate(manifest['reconstructed']):
        key = (entry['original_path'], entry['name'])
        if key in mapping:
            raise ValueError(f'duplicate reconstruction key: {key}')
        mapping[key] = (index, entry)
    if manifest['native_export_count'] != len(mapping):
        raise ValueError('manifest native export count does not match its entries')
    found = set()
    summaries = defaultdict(Counter)
    libraries = []
    for library_index, library in enumerate(inventory['libraries']):
        category = subsystem(library['path'])
        architecture = {(64, 'EM_X86_64'): 'amd64', (32, 'EM_386'): 'i386'}.get(
            (library['elf_class'], library['machine']), f'{library["machine"]}-elf{library["elf_class"]}')
        counts = Counter()
        missing = defaultdict(list)
        implemented = []
        addresses = defaultdict(list)
        for export_index, export in enumerate(library['exports']):
            kind = export['kind']
            counts['export_entries'] += 1
            counts['function_entries' if kind in FUNCTION_KINDS else 'data_or_other_entries'] += 1
            key = (library['path'], export['name'])
            target = mapping.get(key) if architecture == 'amd64' else None
            if target:
                manifest_index, entry = target
                if entry['original_sha256'] != library['sha256']:
                    raise ValueError(f'original digest mismatch for {key}')
                if kind not in FUNCTION_KINDS:
                    raise ValueError(f'function reconstruction maps to non-function export: {key}')
                found.add(key)
                counts['scoped_reconstruction_entries'] += 1
                implemented.append({'name': export['name'], 'inventory_export_index': export_index,
                                    'manifest_reconstructed_index': manifest_index,
                                    'status': 'scoped_implementation_full_parity_unproved',
                                    'scope': entry.get('coverage'), 'source': entry['source'],
                                    'evidence': entry.get('evidence')})
            else:
                counts['unimplemented_entries'] += 1
                missing[kind].append({'name': export['name'], 'inventory_export_index': export_index})
            # These are address-sharing observations, never an assertion that
            # distinct exported names have equivalent semantics or ABI versions.
            if isinstance(export.get('section_index'), int):
                addresses[(kind, export['section_index'], export['address'])].append(
                    {'name': export['name'], 'inventory_export_index': export_index})
        groups = [{'kind': key[0], 'section_index': key[1], 'address': key[2], 'exports': values}
                  for key, values in sorted(addresses.items()) if len(values) > 1]
        counts['same_address_groups'] = len(groups)
        counts['exports_in_same_address_groups'] = sum(len(group['exports']) for group in groups)
        summaries[(category, architecture)].update(counts)
        libraries.append({'inventory_library_index': library_index, 'path': library['path'],
                          'sha256': library['sha256'], 'soname': library['soname'],
                          'architecture': architecture, 'machine': library['machine'],
                          'subsystem': category, 'counts': dict(counts),
                          'scoped_reconstructions': implemented,
                          'unimplemented_exports_by_kind': dict(sorted(missing.items())),
                          'same_address_groups': groups,
                          'full_behavioral_parity': 'unproved'})
    unmatched = set(mapping) - found
    if unmatched:
        raise ValueError(f'reconstruction entries absent from amd64 inventory: {sorted(unmatched)}')
    totals = Counter()
    for library in libraries:
        totals.update(library['counts'])
    admitted = {entry['name']: entry for entry in manifest['reconstructed']}
    memory_names = sorted({'nvmlDeviceGetMemoryInfo', 'nvmlDeviceGetMemoryInfo_v2',
                           'nvmlDeviceGetBAR1MemoryInfo'} & admitted.keys())
    sources = sorted({value for entry in manifest['reconstructed'] for key, value in entry.items()
                      if (key == 'source' or key.endswith('_source')) and isinstance(value, str)})
    implementation_scope = {
        'validation_reference': manifest.get('validation'),
        'source_references': sources,
        'rm_backend_source_referenced': 'src/rm_backend.rs' in sources,
        'memory_api_entries': [{key: admitted[name].get(key) for key in
                                ['name', 'source', 'body_source', 'evidence', 'coverage']}
                               for name in memory_names],
        'temperature_api_admitted': 'nvmlDeviceGetTemperature' in admitted,
        'performance_state_apis': sorted({'nvmlDeviceGetPerformanceState', 'nvmlDeviceGetPowerState'} & admitted.keys()),
        'clock_and_utilization_apis': sorted({'nvmlDeviceGetClockInfo', 'nvmlDeviceGetUtilizationRates'} & admitted.keys()),
        'architecture_apis': sorted({'nvmlDeviceGetArchitecture', 'nvmlDeviceGetCudaComputeCapability'} & admitted.keys()),
        'rm_retry_source_referenced': 'src/rm_retry.rs' in sources,
        'manifest_remaining': manifest.get('remaining', []),
        'interpretation': 'Manifest-admitted names and source/evidence references describe scoped work. They do not prove complete initialization, telemetry or Resource Manager equivalence.',
    }
    return {'schema_version': 1, 'target_release': manifest['target_release'],
            'status': 'partial_reconstruction_full_driver_parity_unproved',
            'count_semantics': 'Counts are exported ELF entries including aliases and repeated names, not independent API behaviors or a completeness percentage.',
            'totals': dict(totals), 'native_manifest_entry_count': len(mapping),
            'implementation_scope': implementation_scope,
            'project_specific_exports_not_vendor_coverage': manifest['extra_project_specific_exports'],
            'subsystems': [{'subsystem': category, 'architecture': architecture, **dict(counts)}
                           for (category, architecture), counts in sorted(summaries.items())],
            'libraries': libraries,
            'limitations': [
                'Static saved inventory only; no vendor library code is executed by this generator.',
                'Manifest entries represent explicitly scoped implementations, not one-to-one behavioral parity.',
                'Same name in another library or the i386 ABI does not inherit an amd64 implementation.',
                'Same ELF address is not proof of semantic equivalence; all original exported entries are retained.',
                'The inventory records data/TLS kinds but not GNU symbol-version definitions, function tables returned dynamically, hidden entry points, relocations, calling conventions or full data/TLS layout.',
                'Full ABI parity also requires those omitted dimensions and runtime state/error/concurrency/fork/hardware behavior.',
                'The selected inventory excludes CUDA toolkit packages, executables, kernel modules, firmware and other driver releases.',
                'Package membership is inventoried; proprietary/public-source licensing provenance is not classified. Driver-distributed bridge libraries may have public source.',
                'The function and data gaps are bounded by the recorded inventory, not a claim of every NVIDIA userspace product.',
            ]}


def markdown(report):
    totals = report['totals']
    scope = report['implementation_scope']
    validation = scope['validation_reference'] or 'the manifest\'s separately recorded validation evidence'
    memory = scope['memory_api_entries']
    if scope['rm_backend_source_referenced']:
        rm_evidence = ('The manifest references src/rm_backend.rs: scoped real RM client/device/subdevice '
                       'allocation, GPU-fd registration, framebuffer/BAR1 controls and cleanup. '
                       f'Consult linked source/evidence and {validation}.')
    elif memory:
        rm_evidence = ('The manifest admits memory API implementations and their source/evidence links. '
                       'Their backing transport and lifecycle scope must be read from those records; '
                       'this ledger does not infer Resource Manager equivalence from exported names.')
    else:
        rm_evidence = ('The manifest admits scoped lifecycle/identity entry points. Their source and evidence '
                       'links define the backing transport; no full RM lifecycle claim is admitted by this ledger.')
    if memory:
        memory_evidence = ('Scoped memory APIs in the manifest: ' + ', '.join(entry['name'] for entry in memory)
                           + f'. See their source/coverage/evidence records and {validation}.')
    else:
        memory_evidence = ('No framebuffer/BAR1 memory API entries are admitted by this manifest. '
                           'Inspect its source/evidence references for any work not yet admitted.')
    thermal_state = ('A temperature API is admitted with its explicit scope; full thermal coverage remains unproved.'
                     if scope['temperature_api_admitted'] else 'No temperature API is admitted by this manifest.')
    if scope['performance_state_apis']:
        thermal_state += ' Scoped performance-state queries: ' + ', '.join(scope['performance_state_apis']) + '. These do not measure power consumption.'
    if scope['rm_retry_source_referenced']:
        rm_evidence += ' The manifest also references recovered ordinary-control retries in src/rm_retry.rs; inspect component evidence for syscall failures and remaining recovery gaps.'
    if scope['clock_and_utilization_apis']:
        thermal_state += ' Scoped clock/utilization queries: ' + ', '.join(scope['clock_and_utilization_apis']) + '; see their cache, response and error evidence.'
    if scope['architecture_apis']:
        thermal_state += ' Scoped architecture queries: ' + ', '.join(scope['architecture_apis']) + '.'
    lines = ['# Userspace parity investigation ledger', '',
             'Full one-to-one parity is **unproved**. No library in this ledger is classified as a complete replacement.', '',
             f'The pinned installed-library inventory contains {len(report["libraries"])} libraries, '
             f'{totals["function_entries"]:,} exported function entries and '
             f'{totals["data_or_other_entries"]:,} data/TLS/other entries. '
             f'The manifest identifies {report["native_manifest_entry_count"]} scoped amd64 reconstructions. '
             'These counts include aliases and are not a completion percentage.', '',
             '| Subsystem | ABI | Function entries | Data/TLS/other | Scoped reconstructions | Unimplemented entries |',
             '|---|---|---:|---:|---:|---:|']
    for row in report['subsystems']:
        lines.append(f'| {row["subsystem"]} | {row["architecture"]} | {row.get("function_entries", 0)} | '
                     f'{row.get("data_or_other_entries", 0)} | {row.get("scoped_reconstruction_entries", 0)} | {row.get("unimplemented_entries", 0)} |')
    lines += ['', '## Investigation checklist', '',
              '| Question | Current evidence and confidence | Status / required evidence |',
              '|---|---|---|',
              '| Which installed exports are missing? | Digest-bound static inventory and manifest; exact within that selection. See parity.json and its input hashes. | Answered for recorded exported entries; hidden/dynamic APIs remain unresolved. |',
              f'| Are the existing scalar and identity paths equivalent? | REA records and component evidence links in the manifest; current validation reference: {validation}. | Partial: tested ordinary paths only; original instrumentation, teardown and alternate state paths remain unproved. |',
              f'| Does initialization reproduce Resource Manager behavior? | {rm_evidence} | Partial/unproved: full NVML attachment and control sequence, allocation flags, alternate failure/error mappings, permissions, concurrency, fork and recovery still need parity evidence. |',
              f'| Are live telemetry and device controls implemented? | {memory_evidence} {thermal_state} | Partial/unresolved: full thermal, clocks, utilization, power, process accounting and controls need their own recovered protocol and changing-value/error tests. Memory query support does not establish those behaviors. |',
              '| Does CUDA execute work? | Existing CUDA coverage is error dictionaries and driver-interface version only. | Unresolved: context, memory, module loading/JIT, launches, synchronization, streams/events, errors, UVM and tool/debug interfaces. |',
              '| Do graphics/display workloads run? | No rendering/display exports are reconstructed in the current manifest. | Unresolved: GLX/EGL/GLES/Vulkan, dispatch tables, window-system/DRM integration, shader compilation, presentation and actual workloads. |',
              '| Do media workloads run? | Existing NVENC and optical flow coverage is version/scalar helpers; no sessions. | Unresolved: encoder/decoder/capture/optical-flow session and buffer lifecycles, outputs, synchronization and failures. |',
              '| Is the exported data/TLS ABI reproduced? | Inventory includes object/TLS exports, including seven TLS data exports per libnvidia-tls ABI. | Unresolved: data layout, TLS models, relocations, dispatch, symbol versions and loader compatibility. |',
              '| Is i386 supported? | Inventoried but no i386 implementation is admitted by this ledger. | Unresolved: separate calling convention, layouts, ELF32 build and real 32-bit workloads. |',
              '| Is cross-hardware/runtime compatibility proved? | Hardware-backed tests record one GTX1650Ti on 595.99.02. | Unresolved: other devices, multi-GPU, MIG, hotplug, excluded/GPU-less states, concurrency, recovery and application compatibility. |',
              '', '## Manifest-recorded remaining work', '',
              *(['- ' + item for item in scope['manifest_remaining']] or ['No remaining-work list was supplied; absence does not establish completion.']),
              '', '## Evidence boundaries', '',
              'The JSON retains every unimplemented export index and name by ELF kind. Indices reference '
              '`libraries[i].exports[j]` in the input inventory; its SHA256 fixes their meaning. '
              'Same-address groups retain each original index, including aliases and repeated names. '
              'An implemented name in one library does not mark another library or architecture implemented.', '',
              'The installed export inventory does not capture symbol-version definitions, dynamic function tables, '
              'hidden symbols or complete data/TLS layouts. Their absence here is an unknown, not evidence that '
              'they do not exist. Graphics/SPIR-V/compiler support categories are library-name routing aids; they '
              'do not establish a recovered feature dependency graph.', '',
              'Package membership is the selection rule, not a proprietary-license classification. '
              'Some driver-distributed bridge libraries may have public source. No claim that every '
              'export counted here is proprietary is made.', '',
              'Regenerate from committed input files into a new directory:', '',
              '```sh', 'python3 tools/parity_report.py --outdir /tmp/nvrs-parity-new', '```', '']
    return '\n'.join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--inventory', type=Path, default=ROOT / 'evidence/inventory/installed-userspace.json')
    parser.add_argument('--manifest', type=Path, default=ROOT / 'evidence/reconstruction-manifest.json')
    parser.add_argument('--outdir', type=Path, required=True, help='New directory; refuses overwrite')
    args = parser.parse_args()
    raw_inventory = args.inventory.read_bytes(); raw_manifest = args.manifest.read_bytes()
    report = build_report(json.loads(raw_inventory), json.loads(raw_manifest))
    report['inputs'] = {'inventory': {'path': str(args.inventory.relative_to(ROOT)) if args.inventory.is_relative_to(ROOT) else str(args.inventory),
                                      'sha256': hashlib.sha256(raw_inventory).hexdigest()},
                        'manifest': {'path': str(args.manifest.relative_to(ROOT)) if args.manifest.is_relative_to(ROOT) else str(args.manifest),
                                     'sha256': hashlib.sha256(raw_manifest).hexdigest()}}
    args.outdir.mkdir()
    (args.outdir / 'parity.json').write_text(json.dumps(report, indent=2) + '\n')
    (args.outdir / 'CHECKLIST.md').write_text(markdown(report))
    print(json.dumps({'status': report['status'], 'native_manifest_entry_count': report['native_manifest_entry_count'],
                      'totals': report['totals'], 'outdir': str(args.outdir)}, indent=2))


if __name__ == '__main__':
    main()
