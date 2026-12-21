"""One-time Beta 8 publication. Never move a tag or replace an existing asset."""
from hashlib import sha256
from io import BytesIO
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tomllib
from zipfile import ZipFile

tag = "v1.0.0-beta.8"
sha = os.environ["GITHUB_SHA"]
repo = "repos/" + os.environ["GITHUB_REPOSITORY"]
run = os.environ["GITHUB_RUN_ID"]
title = "ESO Command Center — Beta 8 · Open beta"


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


def main():
    require(subprocess.check_output(["git", "rev-parse", "HEAD"]).decode().strip() == sha,
            "Wrong checkout")
    require("v" + tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"] == tag,
            "Wrong package version")
    names = {"ESO-Command-Center-" + p for p in
             ("linux-amd64", "windows-x64", "macos-intel", "macos-arm64")}
    artifacts = api("/actions/runs/" + run + "/artifacts")["artifacts"]
    require(len(artifacts) == 4 and {a["name"] for a in artifacts} == names, "Missing builds")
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
    api("/git/refs", "-f", "ref=refs/tags/" + tag, "-f", "sha=" + sha)
    require(api("/git/ref/tags/" + tag)["object"]["sha"] == sha, "Tag mismatch")
    check_sources()
    for name, data in packages.items():
        Path(name).write_bytes(data)
    notes = Path("RELEASE-NOTES.md").read_text().split("\n# ESO Command Center 1.0.0-beta.7")[0]
    Path("beta8-notes.md").write_text(notes.split("\n", 1)[1].strip() + "\n")
    gh("release", "create", tag, "--draft", "--prerelease", "--verify-tag",
       "--title", title, "--notes-file", "beta8-notes.md", *packages)
    staged, = [r for r in api("/releases?per_page=100") if r["tag_name"] == tag]
    path = "/releases/" + str(staged["id"])
    require(staged["draft"] and staged["tag_name"] == tag, "Unexpected draft")
    require({a["name"]: a["digest"] for a in staged["assets"]} ==
            {name: digest(data) for name, data in packages.items()}, "Release digest mismatch")
    require(api("/git/ref/tags/" + tag)["object"]["sha"] == sha, "Tag changed")
    published = api(path, "--method", "PATCH", "-F", "draft=false", "-F", "prerelease=true")
    require(not published["draft"] and published["prerelease"], "Release status mismatch")
    print(published["html_url"])


if __name__ == "__main__":
    main()
