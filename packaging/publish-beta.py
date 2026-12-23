"""Publish a new beta without overwriting a tag or existing release."""
from release_signing import signed_snapshot
import re
from hashlib import sha256
from io import BytesIO
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tomllib
from zipfile import ZipFile

version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
tag = "v" + version
sha = os.environ["GITHUB_SHA"]
repo = "repos/" + os.environ["GITHUB_REPOSITORY"]
run = os.environ["GITHUB_RUN_ID"]
title = "ESO Command Center — Beta " + version.split(".")[-1] + " · Open beta"


def gh(*args):
    return subprocess.check_output(["gh", *args])


def api(path, *args):
    return json.loads(gh("api", repo + path, *args))


def require(ok, reason):
    if not ok:
        raise RuntimeError(reason)


def digest(data):
    return "sha256:" + sha256(data).hexdigest()


def check_sources():
    paths = subprocess.check_output(["git", "ls-files", "-z"]).decode().split("\0")
    expected = {p: digest(Path(p).read_bytes()) for p in paths if p}
    for kind in ["zipball", "tarball"]:
        data = BytesIO(gh("api", repo + "/" + kind + "/" + tag))
        if kind == "zipball":
            with ZipFile(data) as z:
                files = {x.filename.split("/", 1)[1]: digest(z.read(x))
                         for x in z.infolist() if not x.is_dir()}
        else:
            with tarfile.open(fileobj=data, mode="r:gz") as t:
                files = {x.name.split("/", 1)[1]: digest(t.extractfile(x).read())
                         for x in t if x.isfile()}
        require(files == expected, kind + " source mismatch")
        print(kind, len(files), "files verified against", sha, flush=True)


def expected_artifacts(release_tag, defer_arm):
    platforms = {"linux-amd64", "windows-x64", "macos-intel", "macos-arm64"}
    if defer_arm:
        require(release_tag == "v1.0.0-beta.10", "Unexpected partial release")
        platforms.remove("macos-arm64")
    return {"ESO-Command-Center-" + p for p in platforms}


def main():
    require(subprocess.check_output(["git", "rev-parse", "HEAD"]).decode().strip() == sha,
            "Wrong checkout")
    require(re.fullmatch(r"v\d+\.\d+\.\d+-beta\.\d+", tag), "Expected a beta version")
    notes = Path("RELEASE-NOTES.md").read_text().split("\n# ESO Command Center ")[0]
    require(notes.startswith("# ESO Command Center " + version + " "), "Missing current release notes")
    names = expected_artifacts(tag, os.getenv("BETA10_DEFER_ARM") == "true")
    artifacts = api("/actions/runs/" + run + "/artifacts")["artifacts"]
    require(len(artifacts) == len(names) and {a["name"] for a in artifacts} == names, "Missing builds")
    packages = {}
    for a in artifacts:
        require(a["workflow_run"]["head_sha"] == sha, "Wrong build commit")
        data = gh("api", repo + "/actions/artifacts/" + str(a["id"]) + "/zip")
        require(digest(data) == a["digest"], "Artifact digest mismatch")
        with ZipFile(BytesIO(data)) as z:
            require(z.testzip() is None and len(z.namelist()) == 2, "Bad ZIP")
            item, = [n for n in z.namelist() if n.endswith((".deb", ".zip"))]
            require(sha256(z.read(item)).hexdigest() in z.read("SHA256SUMS.txt").decode().lower(),
                    "Inner checksum mismatch")
        packages[a["name"] + ".zip"] = data

    require(api("/branches/main")["commit"]["sha"] == sha, "main changed")
    publish(packages, notes.split("\n", 1)[1].strip())


def release():
    matches = [r for r in api("/releases?per_page=100") if r["tag_name"] == tag]
    require(len(matches) <= 1, "Ambiguous release")
    if not matches:
        return None
    require(matches[0]["draft"], "Already published. Never replace an existing release.")
    return matches[0]


def ensure_tag(allow_create):
    ref = "refs/tags/" + tag
    matches = [r for r in api("/git/matching-refs/tags/" + tag) if r["ref"] == ref]
    require(len(matches) <= 1, "Ambiguous tag")
    if not matches:
        require(allow_create, "Draft exists without its original tag")
        signed = signed_snapshot(sha, tag)
        api("/git/refs", "-f", "ref=" + ref, "-f", "sha=" + signed)
    else:
        signed = matches[0]["object"]["sha"]
    verify_tag(signed)
    return signed


def verify_tag(signed):
    obj = api("/git/ref/tags/" + tag)["object"]
    require(obj["type"] == "commit" and obj["sha"] == signed, "Tag changed")
    source = api("/git/commits/" + sha)
    commit = api("/git/commits/" + signed)
    require(commit["verification"]["verified"], "Unverified release commit")
    require(source["tree"]["sha"] == commit["tree"]["sha"], "Release tree changed")
    if signed != sha:
        require([p["sha"] for p in commit["parents"]] == [sha], "Unexpected release parent")
        require(commit["message"] == f"Release {tag} from verified build {sha[:12]}",
                "Unexpected release snapshot")


def check_draft(draft, body, expected):
    require(draft["draft"] and draft["prerelease"] and draft["tag_name"] == tag
            and draft["name"] == title and draft["body"] == body, "Draft changed")
    existing = {}
    for asset in draft["assets"]:
        name = asset["name"]
        require(name not in existing and name in expected and asset["state"] == "uploaded"
                and asset["digest"] == expected[name], "Conflicting or incomplete release asset")
        existing[name] = asset["digest"]
    return existing


def publish(packages, notes):
    expected = {name: digest(data) for name, data in packages.items()}
    fingerprint = digest(json.dumps(expected, sort_keys=True).encode())
    body = notes + f"\n\n<!-- staging {sha} {fingerprint} -->"
    draft = release()
    signed = ensure_tag(draft is None)
    check_sources()
    if draft is None:
        draft = api("/releases", "--method", "POST", "-f", "tag_name=" + tag,
                    "-f", "name=" + title, "-f", "body=" + body,
                    "-F", "draft=true", "-F", "prerelease=true")
    path = "/releases/" + str(draft["id"])
    existing = check_draft(draft, body, expected)
    for name, data in packages.items():
        if name in existing:
            continue
        verify_tag(signed)
        current = check_draft(api(path), body, expected)
        if name not in current:
            Path(name).write_bytes(data)
            gh("release", "upload", tag, name)
    require(check_draft(api(path), body, expected) == expected, "Release digest mismatch")
    verify_tag(signed)
    require(api("/branches/main")["commit"]["sha"] == sha, "main changed")
    published = api(path, "--method", "PATCH", "-F", "draft=false", "-F", "prerelease=true",
                    "-f", "body=" + notes)
    require(not published["draft"] and published["prerelease"], "Release status mismatch")
    print(published["html_url"])


if __name__ == "__main__":
    main()
