"""Publish only an explicitly requested, fully verified main-branch prerelease."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

from verify_release import ROOT, cargo_version, require, verify_assets


def gh(repo, *args):
    result = subprocess.run(
        ["gh", *args, "--repo", repo],
        text=True, capture_output=True, timeout=180,
    )
    if result.returncode:
        detail = result.stderr.strip()
        token = os.environ.get("GH_TOKEN")
        if token:
            detail = detail.replace(token, "[redacted]")
        raise RuntimeError(f"gh {args[0]} {args[1]} failed: {detail[:2000]}")
    # Serialize release mutations to avoid bursts of GitHub secondary-limit writes.
    if args[:2] in (("release", "create"), ("release", "edit")):
        time.sleep(2)
    return result.stdout


def api(path):
    return json.loads(subprocess.run(
        ["gh", "api", path],
        check=True, text=True, capture_output=True, timeout=60,
    ).stdout)


def main():
    require(os.environ.get("GITHUB_REF") == "refs/heads/main", "Release only from main")
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    version = cargo_version()
    require(re.fullmatch(r"\d+\.\d+\.\d+-(alpha|beta|rc)\.\d+(?:\.\d+){0,2}", version), "Only explicit prerelease versions")
    tag = "v" + version
    require(event["head_commit"]["message"].splitlines()[0] == f"Release INFINITE {tag}",
            "Release commit title must exactly match Cargo.toml version")
    commit = os.environ["GITHUB_SHA"]
    repo = os.environ["GITHUB_REPOSITORY"]
    assets = verify_assets(Path(sys.argv[1]), version, commit, Path(sys.argv[2]))
    require(api(f"repos/{repo}/git/ref/heads/main")["object"]["sha"] == commit,
            "Main changed during the release build; refusing stale release")
    matches = api(f"repos/{repo}/git/matching-refs/tags/{tag}")
    require(all(item["ref"] != f"refs/tags/{tag}" for item in matches),
            "Tag already exists; never overwrite an existing tag")
    # Create an unpublished draft with all assets first. Any failure leaves
    # the draft unpublished; never silently replace an existing release.
    gh(repo, "release", "create", tag, *(str(path) for path in assets),
       "--target", commit, "--title", f"INFINITE {tag}",
       "--notes-file", str(ROOT / "docs" / "lang" / "RELEASE_NOTES.md"),
       "--draft", "--prerelease")
    draft = json.loads(gh(repo, "release", "view", tag, "--json",
                          "tagName,targetCommitish,isDraft,isPrerelease,assets,url"))
    require(draft["isDraft"] and draft["isPrerelease"], "Expected an unpublished prerelease")
    require(draft["tagName"] == tag and draft["targetCommitish"] == commit, "Draft target mismatch")
    require({asset["name"]: asset["size"] for asset in draft["assets"]}
            == {path.name: path.stat().st_size for path in assets}, "Uploaded asset set/size mismatch")
    require(api(f"repos/{repo}/git/ref/heads/main")["object"]["sha"] == commit,
            "Main changed before publication; leave draft unpublished")
    gh(repo, "release", "edit", tag, "--draft=false", "--prerelease")
    release = json.loads(gh(repo, "release", "view", tag, "--json", "tagName,isDraft,isPrerelease,url,assets"))
    require(not release["isDraft"] and release["isPrerelease"], "Release was not published as prerelease")
    tag_ref = api(f"repos/{repo}/git/ref/tags/{tag}")["object"]
    require(tag_ref["sha"] == commit and tag_ref["type"] == "commit", "Published tag target mismatch")
    print(f"Published {release['url']} from {commit}")


if __name__ == "__main__":
    main()
