import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = (Path(__file__).resolve().parent / "verdict.sh").as_posix()
BASH = shutil.which("bash") or "bash"
IDENTITY = ("-c", "user.name=owner", "-c", "user.email=owner@example.com")


def git(repo: Path, *args: str) -> str:
    return subprocess.run(["git", *IDENTITY, *args], cwd=repo, check=True, capture_output=True, text=True).stdout


def verdict(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run([BASH, SCRIPT, *args], cwd=repo, check=False, capture_output=True, text=True)


class Verdict(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        self.repo = Path(self.scratch.name)
        git(self.repo, "init", "-q", "-b", "main")
        self.commit("one")

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def commit(self, text: str) -> None:
        (self.repo / "file.txt").write_text(text)
        git(self.repo, "add", "-A")
        git(self.repo, "commit", "-q", "-m", text)

    def tree(self) -> str:
        return verdict(self.repo, "tree").stdout.strip()

    def test_a_commit_with_no_saved_result_is_refused(self) -> None:
        self.assertEqual(verdict(self.repo, "check", "HEAD").returncode, 1)

    def test_a_saved_pass_lets_the_commit_through(self) -> None:
        verdict(self.repo, "save", self.tree(), "pass", "full")
        self.assertEqual(verdict(self.repo, "check", "HEAD").returncode, 0)

    def test_a_saved_fail_is_refused(self) -> None:
        verdict(self.repo, "save", self.tree(), "fail", "full at test")
        result = verdict(self.repo, "check", "HEAD")
        self.assertEqual(result.returncode, 1)
        self.assertIn("full at test", result.stdout)

    def test_a_pass_does_not_cover_later_changes(self) -> None:
        verdict(self.repo, "save", self.tree(), "pass", "full")
        self.commit("two")
        self.assertEqual(verdict(self.repo, "check", "HEAD").returncode, 1)

    def test_uncommitted_or_untracked_files_give_no_tree(self) -> None:
        self.assertTrue(self.tree())
        (self.repo / "new.txt").write_text("new")
        self.assertEqual(self.tree(), "")


if __name__ == "__main__":
    unittest.main()
