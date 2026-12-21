"""One-time repair for the original unsigned Beta 8 ref."""
from hashlib import sha256
from pathlib import Path
from io import BytesIO
import subprocess
import tarfile
from zipfile import ZipFile

from release_signing import api, require, signed_snapshot

tag = "v1.0.0-beta.8"
source = "a38a066a3d24a386973998f4b75ec518b24f37d8"
repo = "repos/ganjahaze420/ESO-Command-Center"
path = "/releases/491092039"
expected = {
    "ESO-Command-Center-linux-amd64.zip": "sha256:f87bb3e39755d8ae2a922eeed26576d3b939288a860f4e10a81dc686d7bea5db",
    "ESO-Command-Center-macos-arm64.zip": "sha256:40e463f8a156791825ca86449639cdbcef9f0db6de8849d4d65c78dc3a90be5a",
    "ESO-Command-Center-macos-intel.zip": "sha256:0973e419b006b7d0a14b671d137246fb3ba75ceaa9242b68b06291d84cdcbddd",
    "ESO-Command-Center-windows-x64.zip": "sha256:497c278b0bdb41ef18c253c885020f6581d4daffd919135d8cb9eb5c24c04ee1"
}


def gh(*args):
    return subprocess.check_output(["gh", *args])


def digest(data):
    return "sha256:" + sha256(data).hexdigest()


def check_sources(tag):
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
        print(kind, len(files), "files verified against", tag, flush=True)



def main():
    old = api(path)
    require(old["tag_name"] == tag and not old["immutable"] and not old["draft"], "Release changed")
    require(api("/git/ref/tags/" + tag)["object"]["sha"] == source, "Tag changed")
    require({x["name"]: x["digest"] for x in old["assets"]} == expected, "Assets changed")
    sha = "fdf662269b2010dc1a1838f8b714822e97603d23"
    require(api("/git/ref/heads/release/beta8-signed")["object"]["sha"] == sha, "Release branch changed")
    signed = api("/git/commits/" + sha)
    require(signed["verification"]["verified"] and signed["tree"] == api("/git/commits/" + source)["tree"], "Signature or content mismatch")
    check_sources(sha)
    for asset in old["assets"]:
        data = gh("api", repo + "/releases/assets/" + str(asset["id"]), "-H", "Accept: application/octet-stream")
        require(digest(data) == expected[asset["name"]], "Download mismatch")
    require(api("/git/ref/tags/" + tag)["object"]["sha"] == source, "Tag changed")
    # Temporarily unpublish without deleting the release or its asset history.
    draft = api(path, "PATCH", draft=True)
    require(draft["draft"], "Unable to unpublish")
    try:
        api("/git/refs/tags/" + tag, "PATCH", sha=sha, force=False)
        require(api("/git/ref/tags/" + tag)["object"]["sha"] == sha, "Tag mismatch")
        check_sources(tag)
        body = old["body"] + "\n\n**Signature update** — The Beta 8 tag now points to a GitHub-signed release commit. Its source tree and all four packages are unchanged. Existing installations need no update."
        release = api(path, "PATCH", draft=False, prerelease=True, body=body, target_commitish=sha)
        require(not release["draft"] and release["prerelease"], "Publication failed")
    except Exception:
        if api("/git/ref/tags/" + tag)["object"]["sha"] == sha:
            api("/git/refs/tags/" + tag, "PATCH", sha=source, force=True)
        api(path, "PATCH", draft=False, prerelease=True, body=old["body"])
        raise
    require({a["name"]: a["digest"] for a in release["assets"]} == expected, "Assets changed")
    print(release["html_url"])
    if api("/git/ref/heads/release/beta8-signed")["object"]["sha"] == sha:
        api("/git/refs/heads/release/beta8-signed", "DELETE")


if __name__ == "__main__":
    main()
