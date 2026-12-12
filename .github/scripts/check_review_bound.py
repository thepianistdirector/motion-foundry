#!/usr/bin/env python3
"""Evaluate review-bound v1 verdict comments and publish a commit status."""

from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.request
from dataclasses import dataclass
from urllib.parse import quote

ASTRA = "gpt-6.3-astra"
ASTRA_EFFORTS = ("high", "xhigh")
BUILD_EFFORT_RE = re.compile(r"(?m)^[ \t]*(?:Build-effort|Built-by-effort):[ \t]*([^\r\n]*)")
MARKER = "<!-- review-bound v1 -->"
BUILT_BY_RE = re.compile(r"(?m)^[ \t]*Built-by:[ \t]*([^\r\n]*)")
JSON_BLOCK_RE = re.compile(r"```json\s*(.*?)\s*```", re.DOTALL)


def gh_request(url: str, token: str, method: str = "GET", payload: dict | None = None) -> dict | list:
    data = None
    headers = {
        "Accept": "application/vnd.github+json",
        "Authorization": f"Bearer {token}",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "motion-foundry-review-bound",
    }
    if payload is not None:
        data = json.dumps(payload).encode("utf-8")
        headers["Content-Type"] = "application/json"
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.loads(resp.read().decode("utf-8"))


def load_policy() -> dict:
    try:
        raw = subprocess.check_output(
            ["git", "show", "HEAD:.github/review-models.json"],
            text=True,
            stderr=subprocess.DEVNULL,
        )
    except subprocess.CalledProcessError:
        return {}
    return json.loads(raw, object_pairs_hook=unique_fields)


def list_all_comments(repo: str, pr_number: int, token: str) -> list[dict]:
    comments: list[dict] = []
    page = 1
    while True:
        url = f"https://api.github.com/repos/{repo}/issues/{pr_number}/comments?per_page=100&page={page}"
        batch = gh_request(url, token)
        if not isinstance(batch, list):
            raise ValueError("Invalid comment response")
        comments.extend(batch)
        if len(batch) < 100:
            break
        page += 1
    return comments


def resolve_pr_numbers_for_head(repo: str, head_sha: str, token: str) -> list[int]:
    try:
        associated = gh_request(f"https://api.github.com/repos/{repo}/commits/{head_sha}/pulls", token)
    except urllib.error.HTTPError:
        associated = []
    numbers: list[int] = []
    if isinstance(associated, list):
        for pr in associated:
            if (
                isinstance(pr, dict)
                and pr.get("state") == "open"
                and (pr.get("head") or {}).get("sha") == head_sha
                and isinstance(pr.get("number"), int)
            ):
                numbers.append(pr["number"])
    if numbers:
        return sorted(set(numbers))

    # Fallback for fork PRs whose commit is not indexed by /commits/{sha}/pulls.
    page = 1
    while True:
        batch = gh_request(
            f"https://api.github.com/repos/{repo}/pulls?state=open&per_page=100&page={page}",
            token,
        )
        if not isinstance(batch, list) or not batch:
            break
        for pr in batch:
            if (
                isinstance(pr, dict)
                and (pr.get("head") or {}).get("sha") == head_sha
                and isinstance(pr.get("number"), int)
            ):
                numbers.append(pr["number"])
        if len(batch) < 100:
            break
        page += 1
    return sorted(set(numbers))


def resolve_merge_base(repo: str, base_sha: str, head_sha: str, token: str) -> str | None:
    url = f"https://api.github.com/repos/{repo}/compare/{base_sha}...{head_sha}"
    data = gh_request(url, token)
    if not isinstance(data, dict):
        return None
    commit = data.get("merge_base_commit")
    if not isinstance(commit, dict):
        return None
    sha = commit.get("sha")
    return sha if isinstance(sha, str) and sha else None


def post_status(repo: str, sha: str, token: str, state: str, description: str) -> None:
    url = f"https://api.github.com/repos/{repo}/statuses/{sha}"
    payload = {
        "state": state,
        "context": "review-bound",
        "description": description[:140],
    }
    run_id = os.environ.get("GITHUB_RUN_ID", "")
    if run_id.isdecimal():
        payload["target_url"] = f"https://github.com/{repo}/actions/runs/{run_id}"
    gh_request(url, token, method="POST", payload=payload)


def unique_fields(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate record field")
        result[key] = value
    return result


def supported(model, effort, models):
    if not isinstance(model, str) or model not in models:
        return False
    if model == ASTRA:
        return effort in ASTRA_EFFORTS
    # Preserve historical records under the policy that actually named them.
    if model == "gpt-6.2-astra":
        return effort in ("medium", "high", "xhigh")
    return effort == "high" and model != "gemini-4-neon-medium"


def declaration(pr, models, owner_id):
    # An untrusted declaration can disqualify a mismatched receipt, never grant one.
    body = pr.get("body") or ""
    authors = [s.strip() for s in BUILT_BY_RE.findall(body)]
    efforts = [s.strip() for s in BUILD_EFFORT_RE.findall(body)]
    user = (pr.get("user") or {}).get("id")
    if not authors and not efforts and positive(user) and user != owner_id:
        return "external"
    if len(authors) != 1 or authors[0] not in models or authors[0] == "gemini-4-neon-medium":
        return None
    if authors[0] == ASTRA or efforts:
        if len(efforts) != 1 or not supported(authors[0], efforts[0], models):
            return None
    return authors[0]


def reviewer(record, author, models):
    model = record.get("reviewer_model")
    if supported(model, record.get("effort"), models) and models[model] != models.get(author, "external"):
        return models[model]
    return None


def matches(record, author, head, base):
    return (isinstance(record, dict) and record.get("author_model") == author
            and record.get("head_sha") == head and record.get("base_sha") == base
            and type(record.get("round")) is int and 1 <= record["round"] <= 3)


def nonempty(value):
    return isinstance(value, str) and bool(value.strip())


def positive(value):
    return type(value) is int and 0 < value <= 2**53 - 1


def hex_id(value, size=64):
    return isinstance(value, str) and len(value) == size and bool(re.fullmatch("[0-9a-f]+", value))


def body_hash(pr):
    return hashlib.sha256((pr.get("body") or "").strip().encode()).hexdigest()


def owner_records(comments, owner):
    records = {}
    for comment in comments:
        user = comment.get("user") or {}
        body = (comment.get("body") or "").lstrip()
        if (user.get("id") != owner["id"] or user.get("login", "").lower() != owner["login"].lower()
                or not body.startswith(MARKER)):
            continue
        key = comment.get("id")
        if (not positive(key) or key <= next(reversed(records), 0) or not nonempty(comment.get("created_at"))
                or comment["created_at"] != comment.get("updated_at")):
            raise ValueError("Expected ordered, unedited owner records")
        # Keep malformed records in sequence. They can revoke, never authorize.
        blocks = JSON_BLOCK_RE.findall(body) if body.count("```") == 2 else []
        try:
            value = json.loads(blocks[0], object_pairs_hook=unique_fields) if len(blocks) == 1 else None
        except (ValueError, RecursionError):
            value = None
        records[key] = value if isinstance(value, dict) else {}
    return records


OPUS = "claude-opus-5-5"
MODE = "neon-quota-outage"
PENDING = "Need two independent cross-family approvals on this head"


@dataclass(frozen=True)
class Binding:
    repo: str
    number: int
    head: str
    target: str
    base: str
    body: str
    author: str
    effort: str | None
    models: dict

    def in_scope(self, row):
        return (all(k not in row or (positive(row[k]) and row[k] == self.number)
                    for k in ("pr_number", "pull_number"))
                and row.get("target_sha", self.target) == self.target and row.get("repo", self.repo) == self.repo)

    def bound(self, row):
        return (self.in_scope(row) and matches(row, self.author, self.head, self.base)
                and row.get("pr_body_sha256") == self.body and row.get("author_effort") == self.effort
                and (self.effort is not None or "author_effort" not in row))


def correction(record, steps, pairs, binding, compare):
    if record["round"] != 3 or not hex_id(record.get("evidence_sha256")) or len(steps) != 3:
        return False
    findings = set()
    previous = None
    for i, (step, (tech, extra)) in enumerate(zip(steps, pairs), 1):
        sha = step["head_sha"]
        if (step["round"] != i or step["base_sha"] != binding.base or compare(binding.target, sha) != binding.base
                or (previous and previous != sha and compare(previous, sha) != previous)):
            return False
        previous = sha
        if (tech.get("verdict") not in ("CHANGES", "NEEDS_EVIDENCE", "APPROVE")
                or extra.get("verdict") not in ("CLEAR", "FINDINGS")
                or tech["pr_body_sha256"] != extra["pr_body_sha256"]):
            return False
        for row in (tech, extra):
            ids = row["findings"]
            if bool(ids) != (row["verdict"] in ("CHANGES", "NEEDS_EVIDENCE", "FINDINGS")):
                return False
            findings.update(ids)
    fixes = record.get("fixes")
    if (previous == binding.head or compare(previous, binding.head) != previous
            or not isinstance(fixes, list) or not fixes):
        return False
    for fix in fixes:
        if (not isinstance(fix, dict) or not all(nonempty(fix.get(k)) for k in
                ("id", "finding", "correction", "test", "before", "after"))
                or fix["id"] not in findings or not fix["before"].startswith("FAIL ")
                or not fix["after"].startswith("PASS ") or not fix["before"][5:].strip()
                or not fix["after"][5:].strip() or fix["before"][5:].strip() == fix["after"][5:].strip()):
            return False
        findings.remove(fix["id"])
    return not findings


def linked_pairs(steps, records, key, binding):
    """Resolve actual earlier comments, never verdicts embedded in the attestation."""
    pairs = []
    previous = 0
    for step in steps:
        if not (isinstance(step, dict) and binding.in_scope(step) and positive(step.get("round"))
                and hex_id(step.get("head_sha"), 40)
                and hex_id(step.get("base_sha"), 40)):
            return []
        pair = []
        for role in ("technical", "supplementary"):
            ref = step.get(role)
            if not positive(ref) or not previous < ref < key or ref not in records:
                return []
            previous = ref
            row = records[ref]
            ids = row.get("findings")
            if (not binding.in_scope(row) or not matches(row, binding.author, step["head_sha"], step["base_sha"])
                    or row["round"] != step["round"] or row.get("author_effort") != binding.effort
                    or not supported(row.get("reviewer_model"), row.get("effort"), binding.models)
                    or not hex_id(row.get("pr_body_sha256"))
                    or not isinstance(ids, list) or not all(map(nonempty, ids)) or len(set(ids)) != len(ids)):
                return []
            pair.append(row)
        first = reviewer(pair[0], binding.author, binding.models)
        if not first or first == binding.models[pair[1]["reviewer_model"]]:
            return []
        pairs.append(pair)
    return pairs


def verified_ci(record, binding, get):
    run_id = record.get("check_run_id")
    parent = record["rounds"][-1]["head_sha"]
    if not positive(run_id) or not nonempty(record.get("checks")) or record.get("reviewed_parent") != parent:
        return False
    commit = get("/commits/" + binding.head)
    parents = commit["parents"]
    if commit["sha"] != binding.head or len(parents) != 1 or parents[0]["sha"] != parent:
        return False
    run = get(f"/actions/runs/{run_id}")
    return (run["id"] == run_id and run["event"] == "pull_request"
            and run["path"] == ".github/workflows/ci.yml" and run["head_sha"] == binding.head
            and run["head_repository"]["full_name"] == run["repository"]["full_name"] == binding.repo
            and run["status"] == "completed" and run["conclusion"] == "success"
            and any(p["number"] == binding.number for p in run["pull_requests"]))


def archived(key, records, binding, archive, get, compare):
    record = records[key]
    fixed = record.get("kind") == "builder_correction" and record.get("verdict") == "BUILDER_FIXED"
    if not fixed and (record.get("kind"), record.get("verdict")) != ("grouped_review", "RECORDED"):
        return False
    if (not archive or binding.number == 92 or binding.author != ASTRA or binding.effort not in ASTRA_EFFORTS
            or binding.models.get(OPUS) != "anthropic" or binding.models.get(ASTRA) != "openai"
            or not binding.bound(record) or "reviewer_model" in record or record.get("mode") != MODE
            or record.get("repo") != binding.repo or archive.get("repository") != binding.repo
            or record.get("target_sha") != binding.target or record.get("pull_number") != binding.number):
        return False
    pin = archive["pulls"].get(str(binding.number))
    digest = record.get("evidence_sha256")
    quota = record.get("quota_evidence_sha256")
    if (not pin or not hex_id(digest) or not hex_id(quota) or digest == quota or digest != pin["digest"]
            or quota != archive["quotaEvidence"] or pin["candidate"] != binding.head
            or pin["base"] != binding.base or pin["round"] != record["round"]):
        return False
    steps = record.get("rounds") if fixed else [record]
    if not isinstance(steps, list) or len(steps) != (3 if fixed else 1):
        return False
    pairs = linked_pairs(steps, records, key, binding)
    if not pairs or steps[-1]["head_sha"] != pin["reviewed"]:
        return False
    # No intervening objection, replacement, or malformed owner evidence may
    # disappear between the technical and supplementary records or after them.
    refs = [step[role] for step in steps for role in ("technical", "supplementary")]
    if [k for k in records if k >= refs[0]] != refs + [key]:
        return False
    if any(k < refs[0] and row.get("head_sha") == binding.head for k, row in records.items()):
        return False
    seen = set()
    for step, pair in zip(steps, pairs):
        sources = archive["sources"][str(step["round"])]
        for row, model, role in zip(pair, (OPUS, ASTRA), ("opus", "astra")):
            source = row.get("review_id")
            if (row["reviewer_model"] != model or not hex_id(source) or source in seen
                    or source != sources[role] or row.get("evidence_sha256", digest) != digest):
                return False
            seen.add(source)
    tech, extra = pairs[-1]
    if (tech["verdict"] != pin["opus"] or pin["opus"] != "APPROVE" or tech["findings"]
            or extra["verdict"] != pin["astra"]):
        return False
    if fixed:
        return correction(record, steps, pairs, binding, compare) and verified_ci(record, binding, get)
    return (extra["verdict"] == "CLEAR" and all(binding.bound(row) and not row["findings"]
            and row.get("evidence_sha256") == digest for row in (tech, extra)))


def decision(records, binding, archive, get, compare):
    votes = set()
    corrected = False
    for key, row in records.items():
        # Only a well-formed different head establishes that evidence is obsolete.
        if hex_id(row.get("head_sha"), 40) and row["head_sha"] != binding.head:
            continue
        if row.get("verdict") == "BUILDER_FIXED" and row.get("mode") != MODE:
            steps = row.get("rounds")
            if (not binding.bound(row) or "reviewer_model" in row or not isinstance(steps, list)
                    or len(steps) != 3):
                return False, "Incomplete builder correction"
            pairs = linked_pairs(steps, records, key, binding)
            if not pairs or not correction(row, steps, pairs, binding, compare):
                return False, "Unverified builder correction"
            corrected = True
            votes.clear()
            continue
        if not hex_id(row.get("head_sha"), 40):
            votes.clear()
            continue
        family = reviewer(row, binding.author, binding.models)
        if not family:
            if row.get("reviewer_model") != binding.author or row.get("verdict") != "CLEAR":
                votes.clear()
        elif (binding.bound(row) and row.get("verdict") == "APPROVE" and row.get("findings", []) == []
              and (not corrected or row["round"] == 3)):
            votes.add(family)
        else:
            votes.discard(family)
    if len(votes) >= 2:
        return True, "Two independent current approvals"
    if records and archived(next(reversed(records)), records, binding, archive, get, compare):
        return True, "Verified pinned historical evidence"
    return False, PENDING


def trusted_target(get, pr, repo):
    metadata = get("")
    owner = metadata["owner"]
    trusted = os.environ.get("GITHUB_SHA")
    if (not positive(owner["id"]) or owner["login"].lower() != repo.split("/")[0].lower()
            or metadata["full_name"] != repo or pr["base"]["repo"]["full_name"] != repo
            or not hex_id(trusted, 40) or subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() != trusted
            or branch_sha(get, metadata["default_branch"]) != trusted):
        raise ValueError("Untrusted checkout")
    return owner, branch_sha(get, pr["base"]["ref"])


def branch_sha(get, name):
    sha = get("/branches/" + quote(name, safe=""))["commit"]["sha"]
    if not hex_id(sha, 40):
        raise ValueError("Missing live branch")
    return sha


def only_open_head(get, head, number):
    page = 1
    matches = []
    while True:
        items = get(f"/pulls?state=open&per_page=100&page={page}")
        matches.extend(pr["number"] for pr in items if pr["head"]["sha"] == head)
        if len(items) < 100:
            return matches == [number]
        page += 1


# The existing status is a deny-only continuity check. It never supplies votes.
# Bind the ordered prefix of immutable owner comment IDs to this PR and head.
CHECKPOINT = re.compile(r" \[rb1:([1-9][0-9]*):([1-9][0-9]*):([0-9a-f]{32})\]$")


def checkpoint(number, ids):
    if not ids:
        return ""
    ordered = sorted(ids)
    digest = hashlib.sha256(json.dumps(ordered).encode()).hexdigest()[:32]
    return f" [rb1:{number}:{ordered[-1]}:{digest}]"


def event_record(owner, number):
    """A withdrawal may have vanished before the first live comment read."""
    if os.environ.get("GITHUB_EVENT_NAME") != "issue_comment":
        return None
    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as stream:
        event = json.load(stream)
    if event["issue"]["number"] != number:
        raise ValueError("Mismatched issue event")
    comment = event["comment"]
    if comment["user"]["id"] != owner["id"]:
        return None
    bodies = [comment["body"]]
    if event["action"] == "edited":
        bodies.append(event["changes"]["body"]["from"])
    if any(body.lstrip().startswith(MARKER) for body in bodies):
        if not positive(comment["id"]):
            raise ValueError("Invalid owner event ID")
        return comment["id"]
    return None


def missing_prefix(get, binding, records):
    """Return the latest broken prefix, even after subsequent runs or pagination."""
    floor = 0
    page = 1
    while True:
        batch = get(f"/commits/{binding.head}/statuses?per_page=100&page={page}")
        if not isinstance(batch, list):
            raise ValueError("Missing status history")
        for status in batch:
            if status["context"] != "review-bound":
                continue
            description = status.get("description") or ""
            match = CHECKPOINT.search(description)
            if not match:
                if " [rb1:" in description:
                    raise ValueError("Invalid history checkpoint")
                continue
            if int(match[1]) != binding.number:
                continue
            through = int(match[2])
            if through > floor:
                prefix = [key for key in records if key <= through]
                if checkpoint(binding.number, prefix) != match[0]:
                    floor = through
        if len(batch) < 100:
            return floor
        page += 1


def evaluate_pr(repo: str, owner: str, pr_number: int, token: str) -> int:
    def get(path):
        return gh_request(f"https://api.github.com/repos/{repo}" + path, token)

    def compare(left, right):
        return resolve_merge_base(repo, left, right, token)

    path = f"/pulls/{pr_number}"
    pr = get(path)
    head = pr["head"]["sha"]
    event_head = os.environ.get("HEAD_SHA")
    if (pr["state"] != "open" or pr.get("merged") or not hex_id(head, 40)
            or (event_head and head != event_head)):
        return 0

    observed = set()
    passed = False
    message = "Could not verify trusted policy or review evidence"
    try:
        identity, target = trusted_target(get, pr, repo)
        event_id = event_record(identity, pr_number)
        if event_id:
            observed.add(event_id)
        policy = load_policy()
        models = policy["models"]
        author = declaration(pr, models, identity["id"])
        base = compare(target, head)
        if not author:
            message = "Unsupported or ambiguous author declaration or effort"
        elif hex_id(base, 40):
            effort = BUILD_EFFORT_RE.search(pr.get("body") or "")
            binding = Binding(repo, pr_number, head, target, base, body_hash(pr), author,
                              effort[1].strip() if effort else None, models)

            def read():
                rows = owner_records(list_all_comments(repo, pr_number, token), identity)
                observed.update(rows)
                return rows

            records = read()
            archive = None
            if ((pr.get("user") or {}).get("id") == identity["id"]
                    and (pr["head"].get("repo") or {}).get("full_name") == repo):
                archive = policy.get("groupedReviews")
            passed, message = decision(records, binding, archive, get, compare)
            if passed:
                floor = missing_prefix(get, binding, records)
                if event_id and event_id not in records:
                    floor = max(floor, max(observed))
                if floor:
                    # Require an independent new pair in addition to all normal
                    # checks. No archive or previous status can replace either vote.
                    fresh = {k: row for k, row in records.items() if k > floor}
                    passed, _ = decision(fresh, binding, None, get, compare)
                    if not passed:
                        message = "Owner evidence removed. Need fresh independent approvals"
            if passed and (not only_open_head(get, head, pr_number) or records != read()
                           or trusted_target(get, pr, repo) != (identity, target)):
                passed, message = False, "Ambiguous head or changed evidence"
    except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.CalledProcessError):
        passed, message = False, "Could not verify trusted policy or review evidence"

    current = get(path)
    if current["state"] != "open" or current.get("merged") or current["head"]["sha"] != head:
        return 0
    if any(current.get(k) != pr.get(k) for k in ("head", "base", "body", "user")):
        passed, message = False, "PR changed during verification"
    suffix = checkpoint(pr_number, observed)
    post_status(repo, head, token, "success" if passed else "failure", message[:140 - len(suffix)] + suffix)
    return 0


def preflight(repo, number, token, roles):
    """Verify the live reader and owner receipt channel without writing a status."""
    api = f"https://api.github.com/repos/{repo}"

    def get(path):
        return gh_request(api + path, token)

    metadata = get("")
    owner = metadata["owner"]
    user = gh_request("https://api.github.com/user", token)
    if (metadata.get("archived") or not metadata.get("permissions", {}).get("push")
            or not positive(owner["id"]) or user.get("id") != owner["id"]
            or user.get("login") != owner["login"] or owner["login"] != repo.split("/")[0]):
        return False
    tip = branch_sha(get, metadata["default_branch"])
    if subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() != tip:
        return False
    paths = [".github/scripts/check_review_bound.py", ".github/review-models.json",
             ".github/workflows/review-bound.yml", ".github/workflows/ci.yml"]
    if subprocess.check_output(["git", "diff", "--name-only", "HEAD", "--", *paths], text=True).strip():
        return False
    pr = get(f"/pulls/{number}")
    models = load_policy()["models"]
    author = declaration(pr, models, owner["id"])
    if (not author or pr.get("state") != "open" or pr.get("locked", True) or pr.get("merged")
            or pr.get("number") != number or len(roles) != 3):
        return False
    effort = BUILD_EFFORT_RE.search(pr.get("body") or "")
    expected = author if author == "external" else f"{author}@{effort[1].strip() if effort else ''}"
    if roles[0] != expected:
        return False
    families = set()
    for i, item in enumerate(roles):
        if i == 0 and item == "external":
            families.add("external")
            continue
        model, _, level = item.partition("@")
        if not supported(model, level, models):
            return False
        families.add(models[model])
    if len(families) != 3:
        return False
    head = pr["head"]["sha"]
    target = branch_sha(get, pr["base"]["ref"])
    if not hex_id(head, 40) or not hex_id(resolve_merge_base(repo, target, head, token), 40):
        return False
    workflow = get("/actions/workflows/review-bound.yml")
    if workflow.get("state") != "active" or workflow.get("path") != paths[2]:
        return False
    statuses = get(f"/commits/{head}/statuses?per_page=100")
    status = next((s for s in statuses if s.get("context") == "review-bound"), {})
    prefix = f"https://github.com/{repo}/actions/runs/"
    run_id = (status.get("target_url") or "").removeprefix(prefix)
    description = status.get("description") or ""
    marker = CHECKPOINT.search(description)
    if (marker and int(marker[1]) != number) or (not marker and " [rb1:" in description):
        return False
    if (not re.fullmatch("[1-9][0-9]*", run_id) or status.get("target_url") != prefix + run_id
            or (status.get("creator") or {}).get("login") != "github-actions[bot]"
            or not (status.get("state") == "success" or
                    (status.get("state") == "failure" and CHECKPOINT.sub("", description) == PENDING))):
        return False
    run = get("/actions/runs/" + run_id)
    return (run.get("workflow_id") == workflow["id"] and run.get("head_sha") == tip
            and run.get("path") == paths[2] and run.get("status") == "completed"
            and run.get("event") in ("workflow_run", "issue_comment")
            and run.get("conclusion") == "success"
            and isinstance(get(f"/issues/{number}/comments?per_page=1"), list)
            and get(f"/pulls/{number}") == pr and branch_sha(get, pr["base"]["ref"]) == target
            and branch_sha(get, metadata["default_branch"]) == tip)


def resolve_target_pr_numbers(repo: str, pr_number_raw: str, head_sha: str, token: str) -> list[int]:
    if pr_number_raw:
        return [int(pr_number_raw)]
    if head_sha:
        return resolve_pr_numbers_for_head(repo, head_sha, token)
    return []


def evaluate(resolve_only: bool = False, preflight_reviewers=None) -> int:
    token = os.environ.get("GITHUB_TOKEN", "")
    repo = os.environ.get("GITHUB_REPOSITORY", "")
    pr_number_raw = os.environ.get("PR_NUMBER", "").strip()
    head_sha = os.environ.get("HEAD_SHA", "").strip()
    if not token or not repo or (not pr_number_raw and not head_sha):
        print("Missing GITHUB_TOKEN, GITHUB_REPOSITORY, or PR_NUMBER/HEAD_SHA", file=sys.stderr)
        return 1

    if preflight_reviewers is not None:
        try:
            ready = pr_number_raw.isdecimal() and preflight(repo, int(pr_number_raw), token, preflight_reviewers)
        except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.CalledProcessError):
            ready = False
        if ready:
            print("The deployed consumer, independent model pair and owner receipt path are ready.")
            return 0
        print("Stop before review. The consumer, model pair or owner receipt path is unavailable.", file=sys.stderr)
        return 1

    pr_numbers = resolve_target_pr_numbers(repo, pr_number_raw, head_sha, token)
    if resolve_only:
        print(json.dumps(pr_numbers))
        return 0

    owner = repo.split("/", 1)[0]
    if not pr_numbers:
        print(f"No open PR found for head SHA {head_sha}; skipping.")
        return 0

    # A commit status is shared by every PR on that head. Never publish twice.
    return evaluate_pr(repo, owner, pr_numbers[0], token)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--preflight"]:
        raise SystemExit(evaluate(preflight_reviewers=sys.argv[2:]))
    if sys.argv[1:] not in ([], ["--resolve-only"]):
        raise SystemExit("Unknown review-bound command")
    raise SystemExit(evaluate(resolve_only=bool(sys.argv[1:])))
