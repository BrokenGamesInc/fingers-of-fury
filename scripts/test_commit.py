import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASH = "C:/Program Files/Git/bin/bash.exe" if os.name == "nt" else shutil.which("bash") or "bash"
IDENTITY = ("-c", "user.name=owner", "-c", "user.email=owner@example.com")


def git(repo: Path, *args: str) -> str:
    return subprocess.run(["git", *IDENTITY, *args], cwd=repo, check=True, capture_output=True, text=True).stdout


class Commit(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        self.repo = Path(self.scratch.name)
        git(self.repo, "init", "-q", "-b", "main")
        git(self.repo, "config", "commit.gpgsign", "false")
        (self.repo / "scripts").mkdir()
        for name in ("commit.sh", "message.sh"):
            shutil.copy(HERE / name, self.repo / "scripts" / name)
        self.save("Adding the scripts")
        self.save("Adding a careful change")

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def save(self, subject: str) -> None:
        (self.repo / "file.txt").write_text(subject)
        git(self.repo, "add", "-A")
        git(self.repo, "commit", "-q", "-m", subject)

    def amend(self) -> int:
        command = [BASH, "scripts/commit.sh", "--amend"]
        return subprocess.run(command, cwd=self.repo, check=False, capture_output=True).returncode

    def subjects(self) -> list[str]:
        return git(self.repo, "log", "--format=%s").splitlines()

    def test_an_amend_that_cannot_format_keeps_the_commit(self) -> None:
        before = git(self.repo, "rev-parse", "HEAD")
        (self.repo / "Cargo.toml").write_text("not a manifest")
        self.assertNotEqual(self.amend(), 0)
        self.assertEqual(git(self.repo, "rev-parse", "HEAD"), before)

    def test_an_amend_replaces_the_last_commit_and_keeps_its_subject(self) -> None:
        (self.repo / "more.txt").write_text("more")
        self.assertEqual(self.amend(), 0)
        self.assertEqual(self.subjects(), ["Adding a careful change", "Adding the scripts"])
        self.assertIn("more.txt", git(self.repo, "ls-files"))


if __name__ == "__main__":
    unittest.main()
