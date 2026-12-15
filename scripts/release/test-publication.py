#!/usr/bin/env python3
"""Offline candidate authorization, report identity and registry failure tests."""
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
import argparse
from unittest.mock import patch
import urllib.error

spec = importlib.util.spec_from_file_location('publication', Path(__file__).with_name('publish-image.py'))
publication = importlib.util.module_from_spec(spec)
spec.loader.exec_module(publication)


class PublicationTests(unittest.TestCase):
    def test_registry_failures_do_not_expose_docker_diagnostics(self):
        for reason, category in [(b'denied: permission_denied: create_organization_package', 'package_creation_denied'),
                                 (b'unauthorized', 'access_denied'), (b'connection reset', 'connection_failed'),
                                 (b'unknown', 'CalledProcessError')]:
            error = publication.subprocess.CalledProcessError(1, ['docker', 'push'],
                                                             stderr=reason + b' private sentinel')
            self.assertEqual(publication.failure_category(error), category)

    def test_existing_tag_is_refused_before_load_tag_or_push(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / 'image.json'
            built = dict(schema=1, result='passed', local=False, image_id='sha256:' + 'a' * 64,
                         commit='b' * 40, source_sha256='c' * 64)
            path.write_text(json.dumps(built))
            args = argparse.Namespace(image_report=path, visibility='private', create_private=False,
                                      mode='push', qualifications=Path(temporary))
            with patch.object(publication, 'context', return_value='candidate-fixture'), \
                 patch.dict(publication.os.environ, GITHUB_SHA='b' * 40, GITHUB_TOKEN='private sentinel', GITHUB_ACTOR='fixture'), \
                 patch.object(publication, 'source', return_value='c' * 64), \
                 patch.object(publication, 'package'), patch.object(publication, 'qualifications'), \
                 patch.object(publication, 'registry_token', return_value='fixture'), \
                 patch.object(publication, 'manifest', return_value=('sha256:' + 'd' * 64, built['image_id'])), \
                 patch.object(publication, 'docker') as docker:
                with self.assertRaisesRegex(ValueError, 'already exists'):
                    publication.transport(args, {})
                self.assertEqual([call.args[1] for call in docker.call_args_list], ['login'])

    def test_only_manually_selected_protected_main_can_publish(self):
        env = dict(GITHUB_REPOSITORY='epochgrid/epochgrid', GITHUB_REF='refs/heads/main',
                   GITHUB_REF_PROTECTED='true', GITHUB_EVENT_NAME='workflow_dispatch',
                   GITHUB_SHA='a' * 40, GITHUB_RUN_ID='123', GITHUB_RUN_ATTEMPT='2')
        self.assertEqual(publication.context(env), 'candidate-' + 'a' * 40 + '-123-2')
        self.assertEqual(publication.context(env, '1'), 'candidate-' + 'a' * 40 + '-123-1')
        for attempt in ('0', '', '3', '01', '../2'):
            with self.subTest(attempt=attempt), self.assertRaises(ValueError):
                publication.context(env, attempt)
        for key, value in [('GITHUB_REPOSITORY', 'other/epochgrid'), ('GITHUB_REF', 'refs/pull/1/merge'),
                           ('GITHUB_REF_PROTECTED', 'false'), ('GITHUB_EVENT_NAME', 'pull_request'),
                           ('GITHUB_SHA', 'latest'), ('GITHUB_RUN_ID', '../escape')]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                publication.context(dict(env, **{key: value}))

    def test_verification_rerun_uses_only_successful_push_attempt(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            env = dict(GITHUB_REPOSITORY='epochgrid/epochgrid', GITHUB_REF='refs/heads/main',
                       GITHUB_REF_PROTECTED='true', GITHUB_EVENT_NAME='workflow_dispatch',
                       GITHUB_SHA='a' * 40, GITHUB_RUN_ID='123', GITHUB_RUN_ATTEMPT='3',
                       GITHUB_TOKEN='fixture', GITHUB_ACTOR='fixture')
            built = dict(schema=1, result='passed', local=False, image_id='sha256:' + 'b'*64,
                         commit=env['GITHUB_SHA'], source_sha256='c'*64)
            args = argparse.Namespace(mode='verify', visibility='private', create_private=False,
                                      image_report=root / 'image.json', publication_report=root / 'publication.json',
                                      push_attempt='2')
            args.image_report.write_text(json.dumps(built))
            pushed = dict(built, tag=publication.context(env, '2'), result='pushed', package=publication.PACKAGE,
                          visibility='private', registry_digest='sha256:' + 'd'*64)
            with patch.dict(publication.os.environ, env), patch.object(publication, 'package'), \
                 patch.object(publication, 'source', return_value=built['source_sha256']), \
                 patch.object(publication, 'registry_token', return_value='fixture'), \
                 patch.object(publication, 'docker'), patch.object(publication, 'payload') as payload, \
                 patch.object(publication, 'manifest', return_value=(pushed['registry_digest'], built['image_id'])), \
                 patch.object(publication.subprocess, 'run', return_value=argparse.Namespace(returncode=1)), \
                 patch.object(publication.subprocess, 'check_output', return_value=built['image_id']):
                for tag in (publication.context(env, '1'), publication.context(env)):
                    args.publication_report.write_text(json.dumps(dict(pushed, tag=tag)))
                    with self.assertRaisesRegex(ValueError, 'identity mismatch'):
                        publication.transport(args, {})
                payload.assert_not_called()
                args.publication_report.write_text(json.dumps(pushed))
                result = {}
                publication.transport(args, result)
                self.assertEqual((result['tag'], result['result']), (pushed['tag'], 'qualified'))
                self.assertEqual(payload.call_args.args[1], publication.PACKAGE + '@' + pushed['registry_digest'])

    def test_every_suite_and_boundary_must_match_the_exact_image(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            built = dict(image_id='sha256:' + 'a' * 64, commit='b' * 40, source_sha256='c' * 64)
            reports = {**{'qualification-' + suite: dict(built, result='passed', suite=suite)
                         for suite in publication.SUITES}, 'boundary': dict(built, result='passed')}
            for name, report in reports.items():
                (root / (name + '.json')).write_text(json.dumps(report))
            publication.qualifications(root, built)
            for name, report in reports.items():
                path = root / (name + '.json')
                for key, value in [('result', 'failed'), ('image_id', 'sha256:' + 'd' * 64),
                                   ('commit', 'e' * 40), ('source_sha256', 'f' * 64)]:
                    path.write_text(json.dumps(dict(report, **{key: value})))
                    with self.subTest(name=name, key=key), self.assertRaises(ValueError):
                        publication.qualifications(root, built)
                path.write_text(json.dumps(report))
            (root / 'boundary.json').unlink()
            with self.assertRaises(FileNotFoundError):
                publication.qualifications(root, built)

    def test_registry_auth_and_server_errors_are_not_missing_tags(self):
        for code in (401, 403, 429, 500):
            error = urllib.error.HTTPError('https://ghcr.io/fixture', code, 'fixture', {}, None)
            self.addCleanup(error.close)
            with patch.object(publication.urllib.request, 'urlopen', side_effect=error), self.assertRaises(urllib.error.HTTPError):
                publication.request('https://ghcr.io/fixture', {}, missing=True)
        error = urllib.error.HTTPError('https://ghcr.io/fixture', 404, 'fixture', {}, None)
        self.addCleanup(error.close)
        with patch.object(publication.urllib.request, 'urlopen', side_effect=error):
            self.assertIsNone(publication.request('https://ghcr.io/fixture', {}, missing=True)[0])

    def test_manifest_digest_and_candidate_tag_contract(self):
        raw = json.dumps(dict(schemaVersion=2, config=dict(digest='sha256:' + 'a' * 64))).encode()
        expected = 'sha256:' + hashlib.sha256(raw).hexdigest()
        with patch.object(publication, 'request', return_value=(raw, {'Docker-Content-Digest': expected})):
            self.assertEqual(publication.manifest(expected, 'fixture'), (expected, 'sha256:' + 'a' * 64))
            for reference in ('latest', 'v0.1.0', 'candidate-short', '../other'):
                with self.assertRaises(ValueError):
                    publication.manifest(reference, 'fixture')
        with patch.object(publication, 'request', return_value=(raw, {'Docker-Content-Digest': 'wrong'})):
            with self.assertRaises(ValueError):
                publication.manifest(expected, 'fixture')

    def test_no_implicit_package_creation_or_visibility_changes(self):
        with patch.object(publication, 'request', return_value=(None, {})):
            with self.assertRaises(ValueError):
                publication.package('fixture', 'private')
            with self.assertRaises(ValueError):
                publication.package('fixture', 'public', True)
            publication.package('fixture', 'private', True)
        data = dict(owner=dict(login='epochgrid'), visibility='private', name='epochgrid', package_type='container')
        with patch.object(publication, 'request', return_value=(json.dumps(data).encode(), {})):
            publication.package('fixture', 'private')
            with self.assertRaises(ValueError):
                publication.package('fixture', 'public')


if __name__ == '__main__':
    unittest.main()
