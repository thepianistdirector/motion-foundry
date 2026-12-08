import copy
import json
import unittest
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

import validate_quests  # noqa: E402


class TestTandunaQuests(unittest.TestCase):
    def test_repo_quests_file_is_valid(self) -> None:
        quests_path = ROOT / "tanduna/quests.json"
        errors = validate_quests.validate_file(quests_path)
        self.assertEqual(errors, [], f"Unexpected quest validation errors: {errors}")

        data = json.loads(quests_path.read_text(encoding="utf-8"))
        starter_quests = [q for q in data["quests"] if q["difficulty"] == "starter"]
        self.assertGreaterEqual(len(starter_quests), 2, "Expected at least 2 starter quests")

    def test_rejects_cycle_and_invalid_paths(self) -> None:
        base_quest = {
            "id": "MF-Q01",
            "title": "Sample quest",
            "objective": "Do something verifiable.",
            "milestone": "M1",
            "difficulty": "starter",
            "acceptance_criteria": ["Check passes"],
            "scope_paths": ["crates/mf-project/"],
            "test_command": "cargo test -p mf-project",
            "expected_deliverable": "PR with code and tests",
            "depends_on": [],
            "labels": ["quest"],
            "issue_url": "https://github.com/thepianistdirector/motion-foundry/issues/10",
        }
        quests = []
        for i in range(1, 7):
            q = copy.deepcopy(base_quest)
            q["id"] = f"MF-Q0{i}"
            q["issue_url"] = f"https://github.com/thepianistdirector/motion-foundry/issues/{10 + i}"
            quests.append(q)

        # Introduce a cycle and an unsafe scope path.
        quests[0]["depends_on"] = ["MF-Q02"]
        quests[1]["depends_on"] = ["MF-Q01"]
        quests[2]["scope_paths"] = ["../outside"]

        payload = {
            "schema_version": 1,
            "project": {
                "slug": "motion-foundry",
                "repo": "https://github.com/thepianistdirector/motion-foundry",
                "license": "AGPL-3.0-only",
            },
            "quests": quests,
        }
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("cycle" in e for e in errors), errors)
        self.assertTrue(any("repo-relative" in e for e in errors), errors)


if __name__ == "__main__":
    unittest.main()
