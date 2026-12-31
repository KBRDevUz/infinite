"""One-time recovery of the explicitly authorized, previously verified release.
Never overwrite an asset, delete a tag, or publish a different source commit.
"""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time

REPO = 'KBRDevUz/infinite'
COMMIT = 'ae021288a670c0190ae62c4b677f156973a7fd7f'
RUN = 52952541615
VERSION = '0.1.0-alpha.2.1.2'
SOURCE = Path('source').resolve()
sys.path.insert(0, str(SOURCE / 'tools'))
from verify_release import require, verify_assets, cargo_version
from package_extensions import source_config


def gh(*args, binary=False):
    result = subprocess.run(['gh', *args], capture_output=True, timeout=180)
    if result.returncode:
        # Surface the real error, unlike the old publisher.
        raise RuntimeError(result.stderr.decode('utf-8', 'replace'))
    return result.stdout if binary else result.stdout.decode('utf-8')


def api(path, *args):
    return json.loads(gh('api', f'repos/{REPO}/{path}', *args))


def current():
    require(api('git/ref/heads/main')['object']['sha'] == COMMIT, 'Main changed; stop recovery')


def check_original_run():
    current()
    run = api(f'actions/runs/{RUN}')
    require(run['head_sha'] == COMMIT and run['head_branch'] == 'main' and run['event'] == 'push' and run['status'] == 'completed', 'Wrong original run')
    jobs = api(f'actions/runs/{RUN}/jobs?per_page=100')['jobs']
    required = {'documentation', 'rust (ubuntu-latest)', 'rust (windows-latest)', 'rust (macos-latest)', 'verify-packages'}
    require(required <= {j['name'] for j in jobs if j['conclusion'] == 'success'}, 'Original verification not green')
    require(any(j['name'] == 'release' and j['conclusion'] in {'failure','success'} for j in jobs), 'Original publication still active')
    commit = api(f'commits/{COMMIT}')
    require(commit['commit']['message'].splitlines()[0] == f'Release INFINITE v{VERSION}', 'Original release not explicit')
    require(cargo_version() == VERSION, 'Version mismatch')


def find(tag):
    pages = json.loads(gh('api', f'repos/{REPO}/releases?per_page=100', '--paginate', '--slurp'))
    matches = [r for page in pages for r in page if r['tag_name'] == tag]
    require(len(matches) <= 1, f'Ambiguous release {tag}')
    return matches[0] if matches else None


def wait_release(tag, ready=lambda r: True):
    for attempt in range(12):
        r = find(tag)
        if r is not None and ready(r):
            return r
        time.sleep(3)
    raise RuntimeError(f'Release metadata did not become visible: {tag}')


def tag_ref(tag):
    refs = api(f'git/matching-refs/tags/{tag}')
    matches = [r['object'] for r in refs if r['ref'] == 'refs/tags/' + tag]
    require(len(matches) <= 1, f'Ambiguous tag {tag}')
    return matches[0] if matches else None


def check_release(r, tag, title, notes):
    require(r['tag_name'] == tag and r['prerelease'], f'Wrong release identity: {tag}')
    require(r['author']['login'] == 'github-actions[bot]', f'Not a CI-owned release: {tag}')
    require(r['name'] == title and (r['body'] or '').strip() == notes.strip(), f'Release metadata mismatch: {tag}')
    require(r['target_commitish'] == COMMIT, f'Wrong release target: {tag}')
    ref = tag_ref(tag)
    if r['draft']:
        require(ref is None or (ref['sha'] == COMMIT and ref['type'] == 'commit'), f'Existing draft tag mismatch: {tag}')
    else:
        require(ref and ref['type'] == 'commit' and ref['sha'] == COMMIT, f'Published tag target mismatch: {tag}')


def validate_assets(r, paths, complete):
    expected = {p.name: p for p in paths}
    assets = r['assets']
    names = [a['name'] for a in assets]
    require(len(names) == len(set(names)) and set(names) <= set(expected), 'Unexpected asset names')
    if complete:
        require(set(names) == set(expected), 'Missing assets')
    for asset in assets:
        p = expected[asset['name']]
        require(asset['state'] == 'uploaded' and asset['size'] == p.stat().st_size, f'Incomplete or different asset: {p.name}')
        data = gh('api', f'repos/{REPO}/releases/assets/{asset["id"]}', '-H', 'Accept: application/octet-stream', binary=True)
        require(data == p.read_bytes(), f'Asset bytes differ: {p.name}')
    return set(names)


def mutate(*args):
    current()
    time.sleep(2)
    return gh(*args, '--repo', REPO)


def prepare(tag, title, notes, paths):
    r = find(tag)
    if r is None:
        require(tag_ref(tag) is None, f'Tag already exists without release: {tag}')
        mutate('release', 'create', tag, '--target', COMMIT, '--title', title, '--notes', notes, '--draft', '--prerelease')
        r = wait_release(tag)
    require(r is not None, f'Draft not found: {tag}')
    check_release(r, tag, title, notes)
    have = validate_assets(r, paths, complete=not r['draft'])
    for p in paths:
        if p.name not in have:
            require(r['draft'], f'Cannot add asset to public release {tag}')
            mutate('release', 'upload', tag, str(p))
    r = wait_release(tag, lambda r: {a['name'] for a in r['assets'] if a['state'] == 'uploaded'} >= {p.name for p in paths})
    check_release(r, tag, title, notes)
    validate_assets(r, paths, complete=True)
    print(f'Verified exact release assets: {tag}', flush=True)
    return tag, title, notes, paths


def publish(spec):
    tag,title,notes,paths = spec
    r = find(tag)
    check_release(r, tag, title, notes)
    validate_assets(r, paths, complete=True)
    if r['draft']:
        mutate('release', 'edit', tag, '--draft=false', '--prerelease')
    r = wait_release(tag, lambda r: not r['draft'])
    check_release(r, tag, title, notes)
    require(not r['draft'], f'Release still draft: {tag}')
    validate_assets(r, paths, complete=True)
    print(f'Published {r["html_url"]}', flush=True)


def main():
    check_original_run()
    assets = verify_assets(Path('release-assets'), VERSION, COMMIT, Path('extension-assets'))
    specs = []
    for row in source_config(SOURCE):
        tag, asset = row['tag'], row['asset']
        folder = Path('extension-assets') / tag
        notes = f'Independent INFINITE editor package. Verify the SHA-256 file. Source: {COMMIT}. Installation guide: https://github.com/{REPO}/blob/{COMMIT}/Extension/README.md'
        specs.append(prepare(tag, f'INFINITE {row["id"]} extension {tag}', notes, [folder/asset, folder/(asset+'.sha256')]))
    tag = 'v' + VERSION
    specs.append(prepare(tag, f'INFINITE {tag}', (SOURCE/'docs/lang/RELEASE_NOTES.md').read_text(encoding='utf-8'), assets))
    for spec in specs:
        publish(spec)

if __name__ == '__main__':
    main()
