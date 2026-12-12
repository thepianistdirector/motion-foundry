#!/usr/bin/env python3
"""Validate tanduna/quests.json schema, paths, and dependency DAG."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

VALID_MILESTONES = {"M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8", "M9"}
VALID_DIFFICULTIES = {"starter", "intermediate", "advanced"}
VALID_STATUSES = {"open", "done", "superseded"}
QUEST_ID_RE = re.compile(r"^MF-Q\d{2}$")
ISSUE_URL_RE = re.compile(
    r"^https://github\.com/thepianistdirector/motion-foundry/issues/\d+$"
)
WIN_DRIVE_RE = re.compile(r"^[A-Za-z]:")
WAVE_ID_RE = re.compile(r"^W\d+$")
TANDUNA_TASK_ID_RE = re.compile(r"^tsk_[0-9a-f]{32}$")
PLANNED_GAUNTLETS = {"S", "M", "L"}


def _non_empty_str(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def validate_waves(waves: object, errors: list[str]) -> list[str]:
    """Validate the optional top-level wave list and return wave ids in order."""
    if waves is None:
        return []
    if not isinstance(waves, list) or not waves:
        errors.append("waves must be a non-empty list when present")
        return []
    order: list[str] = []
    for idx, wave in enumerate(waves):
        prefix = f"waves[{idx}]"
        if not isinstance(wave, dict):
            errors.append(f"{prefix}: must be an object")
            continue
        wid = wave.get("id")
        if not isinstance(wid, str) or not WAVE_ID_RE.match(wid):
            errors.append(f"{prefix}: id must match W<number> (got {wid!r})")
        elif wid in order:
            errors.append(f"{prefix}: duplicate wave id {wid!r}")
        else:
            order.append(wid)
        for field in ("name", "outcome", "window"):
            if not _non_empty_str(wave.get(field)):
                errors.append(f"{prefix}: {field} must be a non-empty string")
    return order


def in_quarter(q: dict) -> bool:
    """Completion keeps a published slot. Earlier milestones have no wave."""
    return q.get("status") == "open" or (
        q.get("status") == "done" and q.get("wave") is not None
    )


def valid_task_id(value: object) -> bool:
    return isinstance(value, str) and TANDUNA_TASK_ID_RE.fullmatch(value) is not None


def validate_planning_fields(q: dict, prefix: str, wave_order: list[str], errors: list[str]) -> None:
    """Fields that turn a quest into a schedulable, agent-sized unit of work."""
    task_id = q.get("tanduna_task_id")
    planned = in_quarter(q) and q.get("wave") is not None
    if (planned or task_id is not None) and not valid_task_id(task_id):
        errors.append(f"{prefix}: tanduna_task_id must match tsk_<32 hex> (got {task_id!r})")

    budget = q.get("max_changed_lines")
    if budget is not None and (isinstance(budget, bool) or not isinstance(budget, int) or budget <= 0):
        errors.append(f"{prefix}: max_changed_lines must be a positive integer (got {budget!r})")

    wave = q.get("wave")
    if wave is None:
        return
    if q.get("status") == "superseded":
        errors.append(f"{prefix}: a superseded quest is not planned in a wave")
    if wave not in wave_order:
        errors.append(f"{prefix}: unknown wave {wave!r}")
    if q.get("status") == "open":
        gauntlet = q.get("gauntlet")
        if not isinstance(gauntlet, str) or gauntlet not in PLANNED_GAUNTLETS:
            errors.append(f"{prefix}: gauntlet must be one of {sorted(PLANNED_GAUNTLETS)} for a planned quest")
        elif gauntlet == "L" and budget is None:
            errors.append(f"{prefix}: an L quest needs max_changed_lines, its honest line budget")
        instructions = q.get("instructions")
        if (
            not isinstance(instructions, list)
            or not instructions
            or not all(_non_empty_str(i) for i in instructions)
        ):
            errors.append(f"{prefix}: instructions must be a non-empty list of strings for a planned quest")


def validate_data(data: object) -> list[str]:
    errors: list[str] = []
    if not isinstance(data, dict):
        return ["Top-level JSON must be an object"]

    if data.get("schema_version") != 1:
        errors.append("schema_version must be integer 1")

    project = data.get("project")
    if not isinstance(project, dict):
        errors.append("project must be an object")
    else:
        if project.get("slug") != "motion-foundry":
            errors.append("project.slug must be 'motion-foundry'")
        if project.get("repo") != "https://github.com/thepianistdirector/motion-foundry":
            errors.append("project.repo must point to https://github.com/thepianistdirector/motion-foundry")
        if project.get("license") != "AGPL-3.0-only":
            errors.append("project.license must be 'AGPL-3.0-only'")

    wave_order = validate_waves(data.get("waves"), errors)

    quests = data.get("quests")
    if not isinstance(quests, list):
        errors.append("quests must be a list")
        return errors

    if not quests:
        errors.append("quests must be a non-empty list")

    seen_ids: set[str] = set()
    seen_issues: set[str] = set()
    published_tasks: dict[str, str] = {}
    deps_map: dict[str, list[str]] = {}
    wave_of: dict[str, str] = {}
    open_ids: set[str] = set()
    superseded_by: dict[str, object] = {}

    for idx, q in enumerate(quests):
        prefix = f"quests[{idx}]"
        if not isinstance(q, dict):
            errors.append(f"{prefix}: must be an object")
            continue

        qid = q.get("id")
        if not isinstance(qid, str) or not QUEST_ID_RE.match(qid):
            errors.append(f"{prefix}: id must match MF-Q## (got {qid!r})")
        elif qid in seen_ids:
            errors.append(f"{prefix}: duplicate quest id {qid!r}")
        else:
            seen_ids.add(qid)
            prefix = f"quest {qid}"

        for field in ("title", "objective", "test_command", "expected_deliverable"):
            val = q.get(field)
            if not isinstance(val, str) or not val.strip():
                errors.append(f"{prefix}: {field} must be a non-empty string")

        if q.get("status") not in VALID_STATUSES:
            errors.append(f"{prefix}: status must be one of {sorted(VALID_STATUSES)}")

        milestone = q.get("milestone")
        if milestone not in VALID_MILESTONES:
            errors.append(f"{prefix}: milestone must be one of {sorted(VALID_MILESTONES)}")

        difficulty = q.get("difficulty")
        if difficulty not in VALID_DIFFICULTIES:
            errors.append(f"{prefix}: difficulty must be one of {sorted(VALID_DIFFICULTIES)}")

        criteria = q.get("acceptance_criteria")
        if (
            not isinstance(criteria, list)
            or not criteria
            or not all(isinstance(c, str) and c.strip() for c in criteria)
        ):
            errors.append(f"{prefix}: acceptance_criteria must be a non-empty list of strings")

        scope_paths = q.get("scope_paths")
        if (
            not isinstance(scope_paths, list)
            or not scope_paths
            or not all(isinstance(p, str) and p.strip() for p in scope_paths)
        ):
            errors.append(f"{prefix}: scope_paths must be a non-empty list of repo-relative paths")
        else:
            for sp in scope_paths:
                if (
                    sp.startswith("/")
                    or "\\" in sp
                    or WIN_DRIVE_RE.match(sp)
                    or ".." in sp.split("/")
                ):
                    errors.append(
                        f"{prefix}: scope path must be slash-separated repo-relative without '..' or drive prefix: {sp!r}"
                    )

        labels = q.get("labels")
        if (
            not isinstance(labels, list)
            or not labels
            or not all(isinstance(lb, str) and lb.strip() for lb in labels)
            or "quest" not in labels
        ):
            errors.append(f"{prefix}: labels must be a list including 'quest'")

        issue_url = q.get("issue_url")
        if not isinstance(issue_url, str) or not ISSUE_URL_RE.match(issue_url):
            errors.append(f"{prefix}: issue_url must be a valid motion-foundry GitHub issue URL")
        elif issue_url in seen_issues:
            errors.append(f"{prefix}: duplicate issue_url {issue_url!r}")
        else:
            seen_issues.add(issue_url)

        depends_on = q.get("depends_on")
        if not isinstance(depends_on, list) or not all(isinstance(d, str) for d in depends_on):
            errors.append(f"{prefix}: depends_on must be a list of quest IDs")
        elif isinstance(qid, str):
            deps_map[qid] = depends_on

        validate_planning_fields(q, prefix, wave_order, errors)
        if isinstance(qid, str) and q.get("wave") in wave_order:
            wave_of[qid] = q["wave"]
        if isinstance(qid, str) and q.get("status") == "open":
            open_ids.add(qid)
        if isinstance(qid, str) and in_quarter(q):
            task = q.get("tanduna_task_id")
            if isinstance(task, str):
                if task in published_tasks:
                    errors.append(f"{prefix}: duplicate tanduna_task_id shared with {published_tasks[task]}")
                published_tasks[task] = qid
        if q.get("status") == "superseded":
            if isinstance(qid, str):
                superseded_by[qid] = q.get("superseded_by")
        elif "superseded_by" in q:
            errors.append(f"{prefix}: only a superseded quest names superseded_by")

    # A superseded quest points at the live quest that carries its work now.
    for qid, target in superseded_by.items():
        if not isinstance(target, str) or target not in seen_ids:
            errors.append(f"quest {qid}: superseded_by must name an existing quest (got {target!r})")
        elif target in superseded_by:
            errors.append(f"quest {qid}: superseded_by must name a live quest, not superseded {target!r}")

    # Validate dependency references and check for cycles.
    for qid, deps in deps_map.items():
        for dep in deps:
            if dep == qid:
                errors.append(f"quest {qid}: cannot depend on itself")
            elif dep not in seen_ids:
                errors.append(f"quest {qid}: unknown dependency {dep!r}")
            elif (
                qid in wave_of
                and dep in wave_of
                and wave_order.index(wave_of[dep]) > wave_order.index(wave_of[qid])
            ):
                errors.append(f"quest {qid}: depends on {dep!r} from a later wave {wave_of[dep]!r}")
            elif qid not in superseded_by and dep in superseded_by:
                errors.append(f"quest {qid}: depends on superseded quest {dep!r}; depend on {superseded_by[dep]!r}")
            elif qid in wave_of and dep in open_ids and dep not in wave_of:
                errors.append(f"quest {qid}: depends on open quest {dep!r} that is not planned in any wave")

    state: dict[str, int] = {}  # 0=unvisited, 1=visiting, 2=done

    def has_cycle(node: str) -> bool:
        state[node] = 1
        for dep in deps_map.get(node, []):
            if dep not in deps_map:
                continue
            st = state.get(dep, 0)
            if st == 1 or (st == 0 and has_cycle(dep)):
                return True
        state[node] = 2
        return False

    for qid in deps_map:
        if state.get(qid, 0) == 0 and has_cycle(qid):
            errors.append(f"quest dependency cycle detected involving {qid}")
            break

    return errors


def validate_plan(data: dict, plan: dict) -> list[str]:
    """Compare the quarter roster with its publication map, including duplicates."""
    expected = [
        (q["id"], q.get("wave"), q.get("tanduna_task_id"))
        for q in data["quests"] if in_quarter(q)
    ]
    actual = [
        (q["id"], wave["id"], q.get("taskId"))
        for wave in plan["waves"] for q in wave["quests"]
    ]
    for source, rows in (("queue", expected), ("quarter plan", actual)):
        for qid, _, task_id in rows:
            if not valid_task_id(task_id):
                return [f"{source}: {qid} needs a valid published task id"]
    expected.sort()
    actual.sort()
    if actual != expected:
        return ["Quarter plan differs from the published roster in quest id, wave or task id"]
    return []


def validate_file(path: Path) -> list[str]:
    if not path.is_file():
        return [f"Quest file does not exist: {path}"]
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return [f"Invalid JSON in {path}: {exc}"]
    return validate_data(data)


def main(argv: list[str]) -> int:
    target = Path(argv[1]) if len(argv) > 1 else Path(__file__).resolve().parent.parent / "tanduna/quests.json"
    errors = validate_file(target)
    if errors:
        for err in errors:
            print(f"FAIL: {err}", file=sys.stderr)
        return 1
    data = json.loads(target.read_text(encoding="utf-8"))
    print(f"OK: {len(data['quests'])} valid Tanduna quests in {target}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
