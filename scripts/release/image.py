#!/usr/bin/env python3
"""Construct a local runtime image from verified bundle bytes; never publishes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile

from artifact import BINS, PAYLOAD, ROOT, digest, output, source, verify, write_json

DEFINITION = ROOT / 'scripts/release/runtime.Dockerfile'
BASE = 'ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391'


OS_PACKAGES = ('ca-certificates', 'libc6', 'libgcc-s1')
INVENTORY = 'usr/share/epochgrid/os-packages.txt'
RUNTIME_FILES = {
    INVENTORY, 'lib64/ld-linux-x86-64.so.2', 'etc/ssl/certs/ca-certificates.crt',
    *(f'lib/x86_64-linux-gnu/{lib}' for lib in ('libc.so.6', 'libm.so.6', 'libgcc_s.so.1')),
    *(f'usr/share/doc/{pkg}/copyright' for pkg in OS_PACKAGES),
    *('usr/local/' + f if f.startswith('bin/') else 'usr/share/epochgrid/' + f for f in PAYLOAD),
}


def parse_inventory(raw):
    lines = raw.decode('ascii').splitlines()
    if (tuple(line.partition('=')[0] for line in lines) != OS_PACKAGES
            or any(not re.fullmatch(r'[a-z0-9-]+=[0-9][a-zA-Z0-9.+:~-]*', line) for line in lines)):
        raise ValueError('Unexpected runtime package inventory')
    return lines


def image_manifest(image):
    # Read the manifest without installing utilities or executing application code.
    container = output('docker', 'create', image)
    try:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'BUILD.json'
            subprocess.run(['docker', 'cp', container + ':/usr/share/epochgrid/BUILD.json', path],
                           check=True, timeout=30)
            return path.read_bytes()
    finally:
        subprocess.run(['docker', 'rm', container], check=True, stdout=subprocess.DEVNULL)


def inspect_archive(path, image_id, data):
    """Inspect every saved layer, including files hidden by later deletions."""
    with tarfile.open(path) as archive:
        manifests = json.load(archive.extractfile('manifest.json'))
        if len(manifests) != 1:
            raise ValueError('Transport archive must contain exactly one image')
        manifest = manifests[0]
        raw = archive.extractfile(manifest['Config']).read()
        if 'sha256:' + hashlib.sha256(raw).hexdigest() != image_id:
            raise ValueError('Transport config differs from built image ID')
        config = json.loads(raw)
        runtime = config['config']
        if (config['os'], config['architecture'], runtime['User'], runtime['Entrypoint'],
            runtime['Cmd'], runtime['StopSignal']) != (
                'linux', 'amd64', '65532:65532', ['/usr/local/bin/epochgrid-service'], ['--help'], 'SIGINT'):
            raise ValueError('Unexpected image runtime contract')
        if 'EPOCHGRID_PROFILE=production' not in runtime['Env']:
            raise ValueError('Production profile missing')
        labels = runtime['Labels']
        expected = dict(source='https://github.com/epochgrid/epochgrid', revision=data['commit'],
                        version=data['version'], licenses='MPL-2.0')
        if any(labels.get('org.opencontainers.image.' + key) != value for key, value in expected.items()):
            raise ValueError('Image source labels differ from bundle')
        layers = manifest['Layers']
        if len(layers) != len(config['rootfs']['diff_ids']):
            raise ValueError('Layer/config count mismatch')
        entries = 0
        files = set()
        packages = None
        for name, expected_digest in zip(layers, config['rootfs']['diff_ids']):
            with archive.extractfile(name) as stream:
                if 'sha256:' + hashlib.file_digest(stream, 'sha256').hexdigest() != expected_digest:
                    raise ValueError('Corrupt saved layer')
            with tarfile.open(fileobj=archive.extractfile(name), mode='r|') as layer:
                for item in layer:
                    entries += 1
                    name = item.name.removeprefix('./').rstrip('/')
                    if name.startswith('/') or '..' in Path(name).parts:
                        raise ValueError('Unexpected image layer path')
                    if item.isdir():
                        continue
                    if (not item.isfile() or name not in RUNTIME_FILES or name in files
                            or item.mode & 0o6000 or not item.size):
                        raise ValueError('Unexpected file in scratch runtime layer')
                    files.add(name)
                    if name == INVENTORY:
                        if item.size > 4096:
                            raise ValueError('Oversized runtime package inventory')
                        packages = parse_inventory(layer.extractfile(item).read())
        if files != RUNTIME_FILES:
            raise ValueError('Incomplete scratch runtime')
        return dict(layers=len(layers), entries=entries, os_packages=packages)


def check_identity(data, local):
    if data['commit'] != output('git', 'rev-parse', 'HEAD') or data['source_sha256'] != source():
        raise ValueError('Bundle source/revision differs from checkout')
    if not local and (data['local'] or data['dirty'] or output('git', 'status', '--porcelain')):
        raise ValueError('Dirty/local images require --local and cannot be published')
    if data['environment']['os'] != 'ubuntu' or data['environment']['version'] != '24.04':
        raise ValueError('Image requires the Ubuntu 24.04 bundle baseline')
    for native in data['native'].values():
        if tuple(map(int, native['glibc_max'].split('.'))) > (2, 39):
            raise ValueError('Bundle exceeds runtime GLIBC baseline')


def build(args):
    if args.work.exists():
        raise ValueError('Image output already exists; use a fresh --work directory')
    args.work.mkdir(parents=True)
    report = dict(schema=1, result='failed', phase='verify')
    try:
        with tempfile.TemporaryDirectory(prefix='epochgrid-image-') as temporary:
            context = Path(temporary) / 'context'
            verify(argparse.Namespace(archive=args.archive, checksums=args.checksums, output=context,
                                      require_candidate=not args.local, commit=None))
            data = json.loads((context / 'BUILD.json').read_text())
            check_identity(data, args.local)
            definition = DEFINITION.read_text()
            if re.findall(r'^FROM (.*)$', definition, re.M) != [BASE + ' AS dependencies', 'scratch']:
                raise ValueError('Runtime base differs from reviewed digest')
            shutil.copyfile(DEFINITION, context / 'Dockerfile')
            report.update(commit=data['commit'], version=data['version'], source_sha256=data['source_sha256'],
                          local=args.local, base=BASE, platform='linux/amd64',
                          bundle_sha256=digest(args.archive), manifest_sha256=digest(context / 'BUILD.json'),
                          definition_sha256=digest(DEFINITION),
                          binary_sha256={name: digest(context / 'bin' / name) for name in BINS})
            report['phase'] = 'build'
            subprocess.run(['docker', 'build', '--platform', 'linux/amd64',
                            '--iidfile', str(args.work / 'image.id'),
                            '--label', 'org.opencontainers.image.source=https://github.com/epochgrid/epochgrid',
                            '--label', f'org.opencontainers.image.revision={data["commit"]}',
                            '--label', f'org.opencontainers.image.version={data["version"]}',
                            '--label', 'org.opencontainers.image.licenses=MPL-2.0', str(context)], check=True)
            image = (args.work / 'image.id').read_text().strip()
            if not re.fullmatch(r'sha256:[0-9a-f]{64}', image):
                raise ValueError('Invalid Docker config ID')
            report['image_id'] = image
            report['phase'] = 'payload'
            container = output('docker', 'create', image)
            try:
                extracted = Path(temporary) / 'extracted'
                extracted.mkdir()
                for name in PAYLOAD:
                    path = '/usr/local/' + name if name.startswith('bin/') else '/usr/share/epochgrid/' + name
                    destination = extracted / Path(name).name
                    subprocess.run(['docker', 'cp', f'{container}:{path}', str(destination)], check=True)
                    if digest(destination) != digest(context / name):
                        raise ValueError('Image payload differs from verified bundle')
                inventory = extracted / 'os-packages.txt'
                subprocess.run(['docker', 'cp', f'{container}:/usr/share/epochgrid/os-packages.txt', str(inventory)], check=True)
                report['os_packages'] = parse_inventory(inventory.read_bytes())
            finally:
                subprocess.run(['docker', 'rm', container], check=True, stdout=subprocess.DEVNULL)
            report['phase'] = 'export'
            archive = args.work / 'image.tar'
            subprocess.run(['docker', 'save', '--output', str(archive), image], check=True)
            report['phase'] = 'contract'
            report['layer_inspection'] = inspect_archive(archive, image, data)
            if report['layer_inspection']['os_packages'] != report['os_packages']:
                raise ValueError('Transport package inventory differs from image')
            for name in BINS:
                command = ['docker', 'run', '--rm', '--network', 'none', '--read-only',
                           '--cap-drop=ALL', '--security-opt=no-new-privileges', '--entrypoint']
                binary = '/usr/local/bin/' + name
                if output(*command, binary, image, '--version') != f'{name} {data["version"]}':
                    raise ValueError('Image executable version mismatch')
                subprocess.run([*command, binary, image, '--help'], check=True, stdout=subprocess.DEVNULL)
                if 'not found' in output(*command, '/lib64/ld-linux-x86-64.so.2', image, '--list', binary):
                    raise ValueError('Unresolved image native dependency')
            check_identity(data, args.local)
            report.update(transport_sha256=digest(archive), transport_bytes=archive.stat().st_size,
                          result='passed', phase='complete')
    finally:
        write_json(args.work / 'image.json', report)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', type=Path, required=True)
    parser.add_argument('--checksums', type=Path, required=True)
    parser.add_argument('--work', type=Path, required=True)
    parser.add_argument('--local', action='store_true')
    args = parser.parse_args()
    os.chdir(ROOT)
    args.work = args.work.resolve()
    build(args)


if __name__ == '__main__':
    main()
