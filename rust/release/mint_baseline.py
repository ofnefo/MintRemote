"""Pinned MintRemote Windows setup for the two disposable upgrade runners.

Run 52206113521 built this package successfully. Its separate legacy tests failed.
Renew before 2027-01-27 by reviewing another successful windows job of this repository,
its source commit, both DriverVer values and the SHA-256 of the GitHub artifact ZIP.
Update the pins and tests together. Never substitute the newest run or a different fork.
"""
import argparse
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import zipfile

REPO = 'OFNEFO/MintRemote'
REPO_ID = 1514310702
COMMIT = '20a7e4845038475f2fba71a989fc62f19938a077'
RUN = 52206113521
JOB = 161439140202
ARTIFACT = 18014528702
SHA256 = 'be24099c80655bbfb725d7125e7cadf68c8e09a73c6be9855bd1aa5df360850c'
VERSION = '8.1.6'
DRIVER = '8.1.6.8666'
SETUP = f'butterpollo-setup-{VERSION}.exe'


def validate(artifact, job):
    links = artifact.get('workflow_run', {})
    if not (artifact.get('id') == ARTIFACT and artifact.get('name') == 'butterpollo-rust-windows-x64'
            and artifact.get('expired') is False and artifact.get('digest') == 'sha256:' + SHA256
            and links.get('repository_id') == links.get('head_repository_id') == REPO_ID
            and links.get('id') == job.get('run_id') == RUN and links.get('head_sha') == job.get('head_sha') == COMMIT
            and job.get('id') == JOB and job.get('name') == 'windows' and job.get('conclusion') == 'success'):
        raise ValueError('Missing, expired or untrusted MintRemote upgrade baseline. Review pins in mint_baseline.py.')


def fetch(path):
    if os.environ.get('GITHUB_REPOSITORY', '').lower() != REPO.lower():
        raise ValueError('The MintRemote baseline belongs only to its own repository')
    api = ['gh', 'api']
    root = f'repos/{REPO}/actions'
    source = f'{root}/artifacts/{ARTIFACT}'
    try:
        validate(json.loads(subprocess.check_output([*api, source])),
                 json.loads(subprocess.check_output([*api, f'{root}/jobs/{JOB}'])))
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as out:
            subprocess.run([*api, source + '/zip'], check=True, stdout=out)
    except subprocess.CalledProcessError:
        raise SystemExit('Cannot obtain pinned MintRemote baseline. Check actions:read, retention and mint_baseline.py.')
    print(f'MintRemote {VERSION} from {REPO}@{COMMIT}, run {RUN}, job {JOB}, artifact {ARTIFACT}')


def verified_setup(path):
    # No extraction or execution during the token-bearing fetch step. Hash the bytes
    # actually received, before opening the archive, and extract only the pinned name.
    target = path.with_name(SETUP)
    with path.open('rb') as raw:
        digest = hashlib.sha256()
        for block in iter(lambda: raw.read(1024 * 1024), b''):
            digest.update(block)
        if digest.hexdigest() != SHA256:
            raise ValueError('MintRemote baseline artifact SHA-256 mismatch')
        raw.seek(0)
        with zipfile.ZipFile(raw) as archive:
            if archive.namelist().count(SETUP) != 1:
                raise ValueError('Expected exactly one MintRemote setup in the pinned artifact')
            with archive.open(SETUP) as src, target.open('xb') as dst:
                shutil.copyfileobj(src, dst)
    print(f'Verified {SETUP} from artifact {ARTIFACT}, SHA-256 {SHA256}')
    return target


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['fetch', 'verify'])
    parser.add_argument('archive', type=pathlib.Path)
    args = parser.parse_args()
    (fetch if args.action == 'fetch' else verified_setup)(args.archive)
