"""Exercise the release protocol without tokens, network access or a real tag."""
from importlib.util import spec_from_file_location, module_from_spec
from pathlib import Path
import os
import tempfile
import unittest
from unittest.mock import patch

spec = spec_from_file_location("beta", Path(__file__).with_name("publish-beta.py"))
beta = module_from_spec(spec)
with patch.dict(os.environ, GITHUB_SHA="a"*40, GITHUB_RUN_ID="123", GITHUB_REPOSITORY="test/test"):
    spec.loader.exec_module(beta)


class Platforms(unittest.TestCase):
    def test_release_targets(self):
        linux = {"name": "ESO-Command-Center-linux-amd64"}
        windows = {"name": "ESO-Command-Center-windows-x64"}
        retired = {"name": "ESO-Command-Center-macos-intel"}
        beta.validate_targets([windows, linux])
        for files in ([], [linux], [windows], [linux, linux], [linux, retired],
                      [windows, linux, retired], [linux, windows, windows]):
            with self.subTest(files=files), self.assertRaises(RuntimeError):
                beta.validate_targets(files)


class Recovery(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(tmp.name)
        self.ref = None
        self.draft = None
        self.same_tree = True
        self.signed = True
        self.uploads = []
        self.pause = None
        self.packages = {"one.zip": b"one", "two.zip": b"two"}
        for name, fn in [("api", self.api), ("gh", self.upload),
                         ("signed_snapshot", lambda *a: "snapshot"),
                         ("check_sources", lambda: self.stop("sources"))]:
            mock = patch.object(beta, name, fn)
            mock.start()
            self.addCleanup(mock.stop)

    def stop(self, step):
        if step == self.pause:
            self.pause = None
            raise InterruptedError(step)

    def api(self, path, *args):
        fields = dict(s.split("=", 1) for s in args if "=" in s)
        if path == "/branches/main":
            return {"commit": {"sha": beta.sha}}
        if path.startswith("/releases?"):
            return [self.draft] if self.draft else []
        if path.startswith("/git/matching-refs/"):
            return [self.ref] if self.ref else []
        if path == "/git/refs":
            assert self.ref is None
            self.ref = {"ref": fields["ref"], "object": {"sha": fields["sha"], "type": "commit"}}
            self.stop("tag")
            return self.ref
        if path.startswith("/git/ref/"):
            return self.ref
        if path.startswith("/git/commits/"):
            tree = "original" if self.same_tree or path.endswith(beta.sha) else "other"
            return {"tree": {"sha": tree}, "verification": {"verified": self.signed},
                    "parents": [{"sha": beta.sha}],
                    "message": f"Release {beta.tag} from verified build {beta.sha[:12]}"}
        if path == "/releases":
            assert not self.draft
            self.draft = dict(fields, id=1, assets=[], draft=True, prerelease=True)
            self.stop("draft")
            return self.draft
        if path == "/releases/1":
            if "PATCH" in args:
                self.stop("publish")
                self.draft.update(draft=False, body=fields["body"], html_url="mock release")
            return self.draft
        raise AssertionError(path)

    def upload(self, cmd, op, tag, name):
        self.assertEqual((cmd, op, tag), ("release", "upload", beta.tag))
        self.assertNotIn(name, self.uploads)
        self.uploads.append(name)
        self.draft["assets"].append({"name": name, "digest": beta.digest(Path(name).read_bytes()),
                                     "state": "uploaded"})
        self.stop("upload")

    def interrupt(self, when):
        self.pause = when
        with self.assertRaises(InterruptedError):
            beta.publish(self.packages, "Notes")

    def test_retry_each_step(self):
        for step in ("tag", "sources", "draft", "upload", "publish"):
            self.interrupt(step)
        beta.publish(self.packages, "Notes")
        self.assertEqual(self.uploads, list(self.packages))
        self.assertEqual(self.draft["body"], "Notes")
        with self.assertRaisesRegex(RuntimeError, "Already published"):
            beta.publish(self.packages, "Notes")

    def test_source_conflict(self):
        self.interrupt("tag")
        self.same_tree = False
        with self.assertRaisesRegex(RuntimeError, "tree changed"):
            beta.publish(self.packages, "Notes")
        self.same_tree, self.signed = True, False
        with self.assertRaisesRegex(RuntimeError, "Unverified"):
            beta.publish(self.packages, "Notes")
        self.assertIsNone(self.draft)

    def test_partial_conflicts(self):
        self.interrupt("upload")
        with self.assertRaisesRegex(RuntimeError, "Draft changed"):
            beta.publish(dict(self.packages, **{"two.zip": b"rebuild"}), "Notes")
        self.draft["assets"][0]["digest"] = "wrong"
        with self.assertRaisesRegex(RuntimeError, "Conflicting"):
            beta.publish(self.packages, "Notes")
        self.assertEqual(self.uploads, ["one.zip"])
        self.assertTrue(self.draft["draft"])


if __name__ == "__main__":
    unittest.main()
