import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from typing import Any

from ue_report import verdict
from uproject import with_module

BASH = "C:/Program Files/Git/bin/bash.exe"
WINDOWS = os.name == "nt"


def run_script(script: str, *args: str, cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    if WINDOWS:
        return subprocess.run([BASH, *args], cwd=cwd, env=env, capture_output=True, text=True, check=False)
    return subprocess.run([script, *args], cwd=cwd, env=env, capture_output=True, text=True, check=False)


class Modules(unittest.TestCase):
    def test_a_new_module_is_appended(self) -> None:
        project: dict[str, Any] = {
            "FileVersion": 3,
            "Modules": [{"Name": "Game", "Type": "Runtime", "LoadingPhase": "Default"}],
        }
        added = with_module(project, "Core2", "Runtime")
        self.assertEqual([m["Name"] for m in added["Modules"]], ["Game", "Core2"])
        self.assertEqual(len(project["Modules"]), 1)

    def test_a_project_without_modules_gets_a_list(self) -> None:
        self.assertEqual(
            with_module({}, "A", "Editor")["Modules"], [{"Name": "A", "Type": "Editor", "LoadingPhase": "Default"}]
        )

    def test_a_module_already_listed_is_refused(self) -> None:
        with self.assertRaises(ValueError):
            with_module({"Modules": [{"Name": "A"}]}, "A", "Runtime")


class Reports(unittest.TestCase):
    def test_all_passing_is_clean(self) -> None:
        report: dict[str, Any] = {"succeeded": 2, "succeededWithWarnings": 0, "failed": 0, "notRun": 0, "tests": []}
        self.assertEqual(verdict(report), [])

    def test_failures_are_named(self) -> None:
        tests = [
            {"fullTestPath": "Project.A.Add", "state": "Fail"},
            {"fullTestPath": "Project.A.Ok", "state": "Success"},
        ]
        report = {"succeeded": 1, "succeededWithWarnings": 0, "failed": 1, "notRun": 0, "tests": tests}
        self.assertEqual(verdict(report), ["failed: Project.A.Add"])

    def test_no_tests_run_is_a_failure(self) -> None:
        report: dict[str, Any] = {"succeeded": 0, "succeededWithWarnings": 0, "failed": 0, "notRun": 0, "tests": []}
        self.assertEqual(verdict(report), ["no test ran"])

    def test_tests_not_run_are_named(self) -> None:
        tests = [{"fullTestPath": "Project.A.Skip", "state": "NotRun"}]
        report = {"succeeded": 1, "succeededWithWarnings": 0, "failed": 0, "notRun": 1, "tests": tests}
        self.assertEqual(verdict(report), ["not run: Project.A.Skip"])


ROOT = Path(__file__).resolve().parent.parent


def checks_on_fake_engine(mode: str, *checks: str) -> dict[str, subprocess.CompletedProcess[str]]:
    with tempfile.TemporaryDirectory() as scratch:
        repo = Path(scratch) / "repo"
        for part in ("scripts", "quality"):
            shutil.copytree(ROOT / part, repo / part, ignore=shutil.ignore_patterns("__pycache__"))
        (repo / ".clang-tidy").write_text("Checks: -*\n")
        (repo / "Planted.uproject").write_text('{"FileVersion": 3}\n')
        subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
        engine = Path(scratch) / "engine"
        stub = [BASH, str(repo / "scripts/fake-engine.sh")] if WINDOWS else [str(repo / "scripts/fake-engine.sh")]
        subprocess.run([*stub, str(engine), mode], check=True, capture_output=True)
        env = os.environ | {"UE_ROOT": str(engine)}
        runs: dict[str, subprocess.CompletedProcess[str]] = {}
        for c in checks:
            argv = [f"scripts/check/{c}.sh"]
            if WINDOWS:
                argv = [BASH, *argv]
            runs[c] = subprocess.run(argv, cwd=repo, env=env, capture_output=True, text=True, check=False)
        return runs


class FakeEngine(unittest.TestCase):
    def test_every_check_passes_on_a_passing_engine(self) -> None:
        runs = checks_on_fake_engine("pass", "ue-build", "ue-test", "ue-data", "ue-sanitize")
        for check, run in runs.items():
            self.assertEqual(run.returncode, 0, f"{check}: {run.stdout}{run.stderr}")

    def test_builds_cover_unity_non_unity_and_shipping(self) -> None:
        out = checks_on_fake_engine("pass", "ue-build")["ue-build"].stdout
        self.assertIn("UBT PlantedEditor", out)
        self.assertIn("Development", out)
        self.assertIn("-DisableUnity -NoPCH -NoSharedPCH", out)
        self.assertIn("UBT Planted Win64 Shipping", out)

    def test_tests_run_the_project_specs_and_export_a_report(self) -> None:
        out = checks_on_fake_engine("pass", "ue-test")["ue-test"].stdout
        self.assertIn("-ExecCmds=Automation RunTests Project;Quit", out)
        self.assertIn("-ReportExportPath=", out)

    def test_each_sanitizer_gets_its_own_build(self) -> None:
        out = checks_on_fake_engine("pass", "ue-sanitize")["ue-sanitize"].stdout
        for sanitizer in ("ASan", "UBSan", "TSan"):
            self.assertIn(f"-Enable{sanitizer}", out)


if __name__ == "__main__":
    unittest.main()
