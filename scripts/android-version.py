"""Choose the Android version from GitHub's tag names and commit SHAs."""

import os
import re
import sys

STABLE_TAG = re.compile(r"v1\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
# Tauri gives the patch number three digits in Android's version code.
PATCHES_PER_MINOR = 1000


def next_version(tags, retry_sha=None):
    """Reuse a tagged retry or increment the highest stable v1 release."""
    latest = None
    for line in tags:
        tag, sha = line.rstrip().split("\t")
        match = STABLE_TAG.fullmatch(tag)
        if not match:
            continue
        if sha == retry_sha:
            return tag.removeprefix("v")
        version = tuple(map(int, match.groups()))
        if latest is None or version > latest:
            latest = version

    if latest is None:
        return "1.0.0"
    minor, patch = latest
    extra_minors, next_patch = divmod(patch + 1, PATCHES_PER_MINOR)
    return f"1.{minor + extra_minors}.{next_patch}"


if __name__ == "__main__":
    retry_sha = None
    if int(os.environ.get("GITHUB_RUN_ATTEMPT", "1")) > 1:
        retry_sha = os.environ.get("GITHUB_SHA")
    version = next_version(sys.stdin, retry_sha)
    print(f"version={version}")
    print(f"tag=v{version}")
