"""Publish independently pinned editor packages before the matching toolchain."""
import json
import os
from pathlib import Path
import sys
import tempfile

from package_extensions import source_config
from publish_release import api, gh
from verify_release import ROOT, cargo_version, require, verify_assets


def main():
    repo = os.environ["GITHUB_REPOSITORY"]
    commit = os.environ["GITHUB_SHA"]
    version = cargo_version()
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    require(os.environ.get("GITHUB_REF") == "refs/heads/main"
            and event["head_commit"]["message"].splitlines()[0] == f"Release INFINITE v{version}",
            "Explicit matching main release required")
    extension_dir = Path(sys.argv[2])
    verify_assets(Path(sys.argv[1]), version, commit, extension_dir)

    def current():
        require(api(f"repos/{repo}/git/ref/heads/main")["object"]["sha"] == commit,
                "Stale release commit")

    def view(tag):
        return json.loads(gh(repo, "release", "view", tag, "--json",
                             "tagName,targetCommitish,isDraft,isPrerelease,assets,url"))

    def same_assets(release, paths):
        require({a["name"]: a["size"] for a in release["assets"]}
                == {p.name: p.stat().st_size for p in paths}, "Editor release asset mismatch")

    drafts = []
    current()
    for row in source_config(ROOT):
        tag, asset = row["tag"], row["asset"]
        paths = [extension_dir/tag/asset, extension_dir/tag/(asset+".sha256")]
        current()
        refs = api(f"repos/{repo}/git/matching-refs/tags/{tag}")
        exact = [r for r in refs if r["ref"] == "refs/tags/"+tag]
        if exact:
            release = view(tag)
            require(not release["isDraft"] and release["isPrerelease"], "Existing release is not public prerelease")
            same_assets(release, paths)
            with tempfile.TemporaryDirectory() as tmp:
                gh(repo, "release", "download", tag, "--dir", tmp)
                for path in paths:
                    require((Path(tmp)/path.name).read_bytes() == path.read_bytes(),
                            "Existing editor tag differs; bump its version instead")
            continue
        gh(repo, "release", "create", tag, *(str(p) for p in paths), "--target", commit,
           "--title", f"INFINITE {row['id']} extension {tag}", "--draft", "--prerelease",
           "--notes", f"Independent INFINITE editor package. Verify the SHA-256 file. Source: {commit}. "
                      f"Installation guide: https://github.com/{repo}/blob/{commit}/Extension/README.md")
        draft = view(tag)
        require(draft["isDraft"] and draft["isPrerelease"] and draft["targetCommitish"] == commit,
                "Extension draft target mismatch")
        same_assets(draft, paths)
        drafts.append((tag, paths))
    for tag, paths in drafts:
        current()
        gh(repo, "release", "edit", tag, "--draft=false", "--prerelease")
        release = view(tag)
        same_assets(release, paths)
        ref = api(f"repos/{repo}/git/ref/tags/{tag}")["object"]
        require(not release["isDraft"] and release["isPrerelease"] and ref["sha"] == commit
                and ref["type"] == "commit", "Published extension tag target mismatch")
        print(f"Published {release['url']}")


if __name__ == "__main__":
    main()
