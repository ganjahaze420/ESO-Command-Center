"""Sign a release snapshot with GitHub Actions and check the complete Git tree."""
import json
import os
import subprocess
import time


def api(path, method="GET", **fields):
    cmd = ["gh", "api", "repos/" + os.environ["GITHUB_REPOSITORY"] + path, "-X", method]
    if fields:
        cmd += ["--input", "-"]
    data = subprocess.check_output(cmd, input=json.dumps(fields).encode() if fields else None)
    return json.loads(data) if data else None


def require(ok, reason):
    if not ok:
        raise RuntimeError(reason)


def signed_snapshot(source, tag):
    original = api("/git/commits/" + source)
    tree = original["tree"]["sha"]
    if original["verification"]["verified"]:
        return source
    # Leave the author and committer to GitHub so the Actions bot can sign.
    result = api("/git/commits", "POST", tree=tree, parents=[source],
                 message=f"Release {tag} from verified build {source[:12]}")
    sha = result["sha"]
    for attempt in range(5):
        obj = api("/git/commits/" + sha)
        require(obj["tree"]["sha"] == tree and [p["sha"] for p in obj["parents"]] == [source],
                "Release source or ancestry changed")
        if obj["verification"]["verified"]:
            print("Verified signature and identical tree:", sha, tree, flush=True)
            return sha
        time.sleep(2)
    raise RuntimeError("No verified signature: " + obj["verification"]["reason"])
