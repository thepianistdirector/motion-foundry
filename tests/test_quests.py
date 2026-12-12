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
        open_starters = [
            q for q in data["quests"] if q["difficulty"] == "starter" and q["status"] == "open"
        ]
        self.assertGreaterEqual(len(open_starters), 2, "Expected at least 2 open starter quests")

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
            "status": "open",
        }
        quests = []
        for i in range(1, 7):
            q = copy.deepcopy(base_quest)
            q["id"] = f"MF-Q0{i}"
            q["issue_url"] = f"https://github.com/thepianistdirector/motion-foundry/issues/{10 + i}"
            quests.append(q)

        # Introduce a cycle and unsafe scope paths (POSIX traversal, backslash, Windows drive).
        quests[0]["depends_on"] = ["MF-Q02"]
        quests[1]["depends_on"] = ["MF-Q01"]
        quests[2]["scope_paths"] = ["../outside"]
        quests[3]["scope_paths"] = [r"..\outside"]
        quests[4]["scope_paths"] = [r"C:\outside"]
        quests[5]["scope_paths"] = ["D:/outside"]
        quests[5]["status"] = "in-progress"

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
        self.assertTrue(any("MF-Q03" in e and "repo-relative" in e for e in errors), errors)
        self.assertTrue(any("MF-Q04" in e and "repo-relative" in e for e in errors), errors)
        self.assertTrue(any("MF-Q05" in e and "repo-relative" in e for e in errors), errors)
        self.assertTrue(any("MF-Q06" in e and "repo-relative" in e for e in errors), errors)
        self.assertTrue(any("MF-Q06" in e and "status must be one of" in e for e in errors), errors)


def _wave_payload() -> dict:
    """Two waves and three planned quests that satisfy every wave rule."""
    quest = {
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
        "issue_url": "https://github.com/thepianistdirector/motion-foundry/issues/20",
        "status": "open",
        "wave": "W1",
        "gauntlet": "S",
        "instructions": ["Write the failing test first."],
        "tanduna_task_id": "tsk_" + "a" * 32,
    }
    quests = []
    for i, wave in enumerate(("W1", "W1", "W2"), start=1):
        q = copy.deepcopy(quest)
        q["id"] = f"MF-Q0{i}"
        q["issue_url"] = f"https://github.com/thepianistdirector/motion-foundry/issues/{20 + i}"
        q["wave"] = wave
        q["tanduna_task_id"] = f"tsk_{i:032x}"
        quests.append(q)
    quests[2]["depends_on"] = ["MF-Q01"]
    return {
        "schema_version": 1,
        "project": {
            "slug": "motion-foundry",
            "repo": "https://github.com/thepianistdirector/motion-foundry",
            "license": "AGPL-3.0-only",
        },
        "waves": [
            {"id": "W1", "name": "First wave", "outcome": "Something is true.", "window": "Weeks 1-2"},
            {"id": "W2", "name": "Second wave", "outcome": "More is true.", "window": "Weeks 3-4"},
        ],
        "quests": quests,
    }


class TestQuestWaves(unittest.TestCase):
    def test_duplicate_live_task_id_fails(self) -> None:
        payload = _wave_payload()
        payload["quests"][1]["tanduna_task_id"] = payload["quests"][0]["tanduna_task_id"]
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("duplicate tanduna_task_id" in e for e in errors), errors)

    def test_matching_invalid_publication_ids_are_not_a_match(self) -> None:
        for invalid in (None, "", "tsk_short", "tsk_" + "0" * 32 + "\n"):
            queue = json.loads((ROOT / "tanduna/quests.json").read_text())
            plan = json.loads((ROOT / "tanduna/quarter-plan.json").read_text())
            item = plan["waves"][0]["quests"][0]
            quest = next(q for q in queue["quests"] if q["id"] == item["id"])
            item["taskId"] = quest["tanduna_task_id"] = invalid
            with self.subTest(invalid=invalid):
                self.assertTrue(validate_quests.validate_plan(queue, plan))
                self.assertTrue(validate_quests.validate_data(queue))
        del item["taskId"]
        del quest["tanduna_task_id"]
        self.assertTrue(validate_quests.validate_plan(queue, plan))
        self.assertTrue(validate_quests.validate_data(queue))

    def test_completing_a_wave_member_preserves_its_publication(self) -> None:
        queue = json.loads((ROOT / "tanduna/quests.json").read_text())
        plan = json.loads((ROOT / "tanduna/quarter-plan.json").read_text())
        for code in ("MF-Q04", "MF-Q05", "MF-Q11"):
            with self.subTest(code=code):
                quest = next(q for q in queue["quests"] if q["id"] == code)
                quest["status"] = "done"
                self.assertEqual(validate_quests.validate_data(queue), [])
                self.assertEqual(validate_quests.validate_plan(queue, plan), [])
                truncated = copy.deepcopy(plan)
                items = truncated["waves"][0]["quests"]
                items.remove(next(q for q in items if q["id"] == code))
                self.assertTrue(validate_quests.validate_plan(queue, truncated))
        quest["tanduna_task_id"] = next(
            q["tanduna_task_id"] for q in queue["quests"] if q["id"] == "MF-Q04"
        )
        self.assertTrue(validate_quests.validate_data(queue))
        quest["tanduna_task_id"] = None
        self.assertTrue(validate_quests.validate_data(queue))

    def test_quarter_wave_and_identity_match_the_published_roster(self) -> None:
        queue = json.loads((ROOT / "tanduna/quests.json").read_text())
        plan = json.loads((ROOT / "tanduna/quarter-plan.json").read_text())
        self.assertEqual(validate_quests.validate_plan(queue, plan), [])
        for key in ("id", "taskId"):
            changed = copy.deepcopy(plan)
            changed["waves"][0]["quests"][0][key] = "changed"
            self.assertTrue(validate_quests.validate_plan(queue, changed), key)
        plan["waves"][1]["quests"].append(plan["waves"][0]["quests"].pop())
        self.assertTrue(validate_quests.validate_plan(queue, plan))

    def test_valid_wave_payload_passes(self) -> None:
        self.assertEqual(validate_quests.validate_data(_wave_payload()), [])

    def test_wave_must_be_declared(self) -> None:
        payload = _wave_payload()
        payload["quests"][0]["wave"] = "W9"
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q01" in e and "unknown wave" in e for e in errors), errors)

    def test_wave_fields_are_required(self) -> None:
        payload = _wave_payload()
        del payload["waves"][1]["outcome"]
        payload["waves"].append(dict(payload["waves"][0]))
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("waves[1]" in e and "outcome" in e for e in errors), errors)
        self.assertTrue(any("duplicate wave id" in e for e in errors), errors)

    def test_planned_quest_needs_instructions_and_a_known_gauntlet(self) -> None:
        payload = _wave_payload()
        payload["quests"][0]["gauntlet"] = "XL"
        payload["quests"][1]["instructions"] = []
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q01" in e and "gauntlet" in e for e in errors), errors)
        self.assertTrue(any("MF-Q02" in e and "instructions" in e for e in errors), errors)

    def test_large_quest_is_allowed_with_a_line_budget(self) -> None:
        payload = _wave_payload()
        payload["quests"][0]["gauntlet"] = "L"
        payload["quests"][0]["max_changed_lines"] = 1200
        self.assertEqual(validate_quests.validate_data(payload), [])

    def test_line_budget_must_be_a_positive_integer(self) -> None:
        payload = _wave_payload()
        payload["quests"][0]["max_changed_lines"] = 0
        payload["quests"][1]["max_changed_lines"] = "900"
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q01" in e and "max_changed_lines" in e for e in errors), errors)
        self.assertTrue(any("MF-Q02" in e and "max_changed_lines" in e for e in errors), errors)

    def test_large_quest_needs_a_line_budget(self) -> None:
        payload = _wave_payload()
        payload["quests"][0]["gauntlet"] = "L"
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q01" in e and "max_changed_lines" in e for e in errors), errors)


class TestSupersededQuests(unittest.TestCase):
    def _payload(self) -> dict:
        payload = _wave_payload()
        old = copy.deepcopy(payload["quests"][1])
        old["id"] = "MF-Q04"
        old["issue_url"] = "https://github.com/thepianistdirector/motion-foundry/issues/30"
        old["status"] = "superseded"
        old["superseded_by"] = "MF-Q03"
        del old["wave"]
        payload["quests"].append(old)
        return payload

    def test_superseded_quest_naming_its_replacement_passes(self) -> None:
        self.assertEqual(validate_quests.validate_data(self._payload()), [])

    def test_superseded_quest_must_name_an_existing_replacement(self) -> None:
        payload = self._payload()
        payload["quests"][3]["superseded_by"] = "MF-Q99"
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q04" in e and "superseded_by" in e for e in errors), errors)
        del payload["quests"][3]["superseded_by"]
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q04" in e and "superseded_by" in e for e in errors), errors)

    def test_replacement_must_be_a_live_quest(self) -> None:
        payload = self._payload()
        payload["quests"][3]["superseded_by"] = "MF-Q04"
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q04" in e and "superseded_by" in e for e in errors), errors)

    def test_superseded_quest_is_not_planned_in_a_wave(self) -> None:
        payload = self._payload()
        payload["quests"][3]["wave"] = "W1"
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q04" in e and "wave" in e for e in errors), errors)

    def test_only_superseded_quests_name_a_replacement(self) -> None:
        payload = self._payload()
        payload["quests"][0]["superseded_by"] = "MF-Q03"
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q01" in e and "superseded_by" in e for e in errors), errors)

    def test_open_quest_cannot_depend_on_a_superseded_quest(self) -> None:
        payload = self._payload()
        payload["quests"][2]["depends_on"] = ["MF-Q04"]
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q03" in e and "superseded" in e for e in errors), errors)

    def test_non_string_gauntlet_is_an_error_not_a_crash(self) -> None:
        payload = _wave_payload()
        payload["quests"][0]["gauntlet"] = ["M"]
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q01" in e and "gauntlet" in e for e in errors), errors)

    def test_planned_quest_cannot_depend_on_an_open_unplanned_quest(self) -> None:
        payload = _wave_payload()
        del payload["quests"][0]["wave"]
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q03" in e and "not planned in any wave" in e for e in errors), errors)

    def test_dependency_cannot_point_to_a_later_wave(self) -> None:
        payload = _wave_payload()
        payload["quests"][0]["depends_on"] = ["MF-Q03"]
        payload["quests"][2]["depends_on"] = []
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q01" in e and "later wave" in e for e in errors), errors)

    def test_tanduna_task_id_format(self) -> None:
        payload = _wave_payload()
        payload["quests"][0]["tanduna_task_id"] = "task-1"
        errors = validate_quests.validate_data(payload)
        self.assertTrue(any("MF-Q01" in e and "tanduna_task_id" in e for e in errors), errors)


if __name__ == "__main__":
    unittest.main()
