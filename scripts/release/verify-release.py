#!/usr/bin/env python3
"""Online consumer verification. Authenticate metadata before parsing its claims."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import urllib.error
import urllib.request

from artifact import BINS, digest, verify
from evidence import verify_release_evidence
from inventory import validate_spdx
from release import HEX, REPOSITORY, SHA, WORKFLOW, matches, prerelease, read_json, require, validate_manifest

GH_VERSION = '2.108.0'
REPOSITORY_ID = '1360374944'
ISSUER = 'https://token.actions.githubusercontent.com'
PROVENANCE = 'https://slsa.dev/provenance/v1'
METADATA = 'https://epochgrid.org/attestations/release/v1'
DISTRIBUTION = 'https://epochgrid.org/attestations/distribution/v1'


def verified_statement(results, subject_digest, commit, predicate, run=None, later_attempt=False):
    require(isinstance(results, list) and bool(results), 'No verified attestations')
    for result in results:
        try:
            verified = result['verificationResult']
            cert = verified['signature']['certificate']
            expected = dict(issuer=ISSUER, sourceRepositoryURI='https://github.com/' + REPOSITORY,
                            sourceRepositoryIdentifier=REPOSITORY_ID, sourceRepositoryDigest=commit,
                            sourceRepositoryRef='refs/heads/main', buildSignerDigest=commit,
                            subjectAlternativeName='https://github.com/' + REPOSITORY + '/' + WORKFLOW + '@refs/heads/main',
                            runnerEnvironment='github-hosted')
            require(all(cert.get(k) == v for k, v in expected.items()), 'Certificate identity mismatch')
            if run is not None:
                prefix = 'https://github.com/' + REPOSITORY + '/actions/runs/' + run['run_id'] + '/attempts/'
                invocation = cert.get('runInvocationURI', '')
                require(invocation.startswith(prefix), 'Signing run differs')
                attempt = invocation.removeprefix(prefix)
                require(matches(r'[1-9][0-9]*', attempt) and
                        (int(attempt) >= int(run['run_attempt']) if later_attempt else attempt == run['run_attempt']),
                        'Signing attempt differs')
            statement = verified['statement']
            require(statement['_type'] == 'https://in-toto.io/Statement/v1'
                    and statement['predicateType'] == predicate, 'Attestation statement type mismatch')
            require(any(s.get('digest') == {'sha256': subject_digest} for s in statement['subject']),
                    'Attestation subject mismatch')
            require(bool(verified['verifiedTimestamps']), 'Missing verified signing timestamp')
            return statement
        except (ValueError, KeyError, TypeError):
            continue
    raise ValueError('No attestation satisfies the complete release policy')


def fetch_bundles(directory, subject_digest):
    """Fetch untrusted Sigstore inputs only. gh still verifies every selected statement."""
    require(matches(HEX, subject_digest), 'Invalid attestation subject')
    path = directory / (subject_digest + '.jsonl')
    if path.exists():
        return path
    url = f'https://api.github.com/repos/{REPOSITORY}/attestations/sha256:{subject_digest}?per_page=100'
    limit = 16 * 1024 * 1024
    try:
        with urllib.request.urlopen(url, timeout=30) as response:
            raw = response.read(limit + 1)
    except urllib.error.HTTPError as exc:
        if exc.code in (403, 429):
            raise ValueError('Public API access limited. Retry later or use authenticated verification.') from None
        raise ValueError(f'Public attestation lookup failed (HTTP {exc.code}). Check release availability.') from None
    except OSError:
        raise ValueError('Cannot reach public attestation service. Check network and TLS trust.') from None
    require(len(raw) <= limit, 'Public attestation response too large')
    items = json.loads(raw)['attestations']
    require(isinstance(items, list) and 0 < len(items) <= 100, 'Missing or invalid public attestations')
    with path.open('x') as out:
        for item in items:
            require(isinstance(item, dict) and isinstance(item.get('bundle'), dict), 'Invalid attestation bundle')
            out.write(json.dumps(item['bundle']) + '\n')
    return path


def attest(subject, commit, predicate, subject_digest, run=None, later_attempt=False, *, bundles=None):
    # No unsigned bundle decoding or user-supplied verification JSON is accepted.
    require(subprocess.check_output(['gh', '--version'], text=True).splitlines()[0].startswith(
        'gh version ' + GH_VERSION + ' '), 'Unsupported GitHub CLI version')
    command = ['gh', 'attestation', 'verify', str(subject), '--repo', REPOSITORY,
               '--hostname', 'github.com', '--cert-oidc-issuer', ISSUER,
               '--signer-workflow', REPOSITORY + '/' + WORKFLOW,
               '--signer-digest', commit, '--source-digest', commit, '--source-ref', 'refs/heads/main',
               '--deny-self-hosted-runners', '--predicate-type', predicate, '--format', 'json']
    if bundles is not None:
        command.extend(['--bundle', str(fetch_bundles(bundles, subject_digest))])
    result = subprocess.run(command, check=True, capture_output=True, text=True, timeout=120)
    return verified_statement(json.loads(result.stdout), subject_digest, commit, predicate, run, later_attempt)


def verify_release(directory, commit, version, execute=False, distribution=False, *, anonymous=False):
    with tempfile.TemporaryDirectory(prefix='epochgrid-attestations-') as tmp:
        return verify_payload(directory, commit, version, execute, distribution, Path(tmp) if anonymous else None)


def verify_payload(directory, commit, version, execute, distribution, bundles):
    require(matches(SHA, commit), 'Expected full source SHA is required')
    prerelease(version)
    manifest_path = directory / 'RELEASE.json'
    require(not manifest_path.is_symlink(), 'Linked release manifest')
    manifest_digest = digest(manifest_path)
    attest(manifest_path, commit, METADATA, manifest_digest, bundles=bundles)
    data = read_json(manifest_path)
    identity = data['identity']
    require(identity['repository'] == REPOSITORY and identity['repository_id'] == REPOSITORY_ID
            and identity['commit'] == commit and identity['version'] == version
            and identity['tag'] == prerelease(version) and identity['workflow'] == WORKFLOW,
            'Authenticated manifest differs from requested release')
    require(matches(r'[1-9][0-9]*', identity['run_id']) and matches(r'[1-9][0-9]*', identity['run_attempt']),
            'Invalid release run identity')
    # Verify the run again now that its identity is read from authenticated bytes.
    statement = attest(manifest_path, commit, METADATA, manifest_digest, identity, bundles=bundles)
    require(digest(manifest_path) == manifest_digest, 'Manifest changed during verification')
    require(statement['predicate'] == {'identity': identity, 'kind': 'release-metadata',
                                      'policy_version': 1}, 'Release predicate mismatch')
    validate_manifest(data, identity, directory)
    archive = verify_release_evidence(directory, data)
    validate_spdx(read_json(directory / 'rust.spdx.json'), archive['sha256'])
    validate_spdx(read_json(directory / 'image.spdx.json'), data['image']['config_id'].removeprefix('sha256:'))
    attest(directory / archive['name'], commit, PROVENANCE, archive['sha256'], identity, bundles=bundles)
    image = data['image']
    attest('oci://' + image['repository'] + '@' + image['registry_digest'], commit, PROVENANCE,
           image['registry_digest'].removeprefix('sha256:'), identity, bundles=bundles)
    if distribution:
        proof = attest('oci://' + image['repository'] + '@' + image['registry_digest'], commit, DISTRIBUTION,
                       image['registry_digest'].removeprefix('sha256:'), identity, later_attempt=True, bundles=bundles)['predicate']
        require(proof['result'] == 'verified' and proof['immutable'] is True and proof['draft'] is False
                and type(proof['release_id']) is int and proof['release_id'] > 0 and proof['identity'] == identity,
                'Missing immutable distribution evidence')
    with tempfile.TemporaryDirectory(prefix='epochgrid-consumer-') as temporary:
        root = Path(temporary)
        sums = root / 'SHA256SUMS'
        sums.write_text(archive['sha256'] + '  ' + archive['name'] + '\n')
        bundle = root / 'bundle'
        verify(argparse.Namespace(archive=directory / archive['name'], checksums=sums, output=bundle,
                                  require_candidate=True, commit=commit))
        built = read_json(bundle / 'BUILD.json')
        require(digest(bundle / 'BUILD.json') == data['build']['manifest_sha256']
                and built['version'] == version and built['source_sha256'] == data['source_sha256']
                and built['lock_sha256'] == data['build']['lock_sha256'], 'Verified bundle identity mismatch')
        for name in BINS:
            require(digest(bundle / 'bin' / name) == data['build']['binary_sha256'][name], 'Binary digest mismatch')
        if execute:
            # Keep runner credentials and tool configuration out of the payload.
            env = {'PATH': '/usr/bin:/bin', 'HOME': str(root), 'LANG': 'C.UTF-8'}
            for name in BINS:
                require(subprocess.check_output([str(bundle / 'bin' / name), '--version'], text=True, env=env,
                                                timeout=30).strip() == name + ' ' + version, 'Binary version mismatch')
                subprocess.run([str(bundle / 'bin' / name), '--help'], check=True, timeout=30, env=env,
                               stdout=subprocess.DEVNULL)
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--assets', type=Path, required=True)
    parser.add_argument('--commit', required=True)
    parser.add_argument('--version', required=True)
    parser.add_argument('--execute', action='store_true', help='Run verified bundle help/version on supported Linux')
    parser.add_argument('--anonymous', action='store_true',
                        help='Fetch public attestation bundles without GitHub login (still requires network)')
    args = parser.parse_args()
    try:
        verify_release(args.assets, args.commit, args.version, args.execute, distribution=True,
                       anonymous=args.anonymous)
    except subprocess.CalledProcessError as exc:
        if exc.returncode == 4 and exc.cmd[0] == 'gh':
            parser.error('GitHub login required. Use --anonymous for a public release or run gh auth login.')
        parser.error('Verification command failed. Check the pinned tools, subject, network and trust settings.')
    except subprocess.TimeoutExpired:
        parser.error('Verification timed out. Check network and retry before installing.')
    except (json.JSONDecodeError, KeyError, TypeError, UnicodeError):
        parser.error('Malformed release or attestation data.')
    except OSError:
        parser.error('Cannot access required files or tools. Check the asset directory and gh on PATH.')
    except ValueError as exc:
        parser.error(str(exc))
    print('Release signatures, policy and bundle integrity verified')


if __name__ == '__main__':
    main()
