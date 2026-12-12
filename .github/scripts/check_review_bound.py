#!/usr/bin/env python3
"""Evaluate review-bound v1 verdict comments and publish a commit status."""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.request

ASTRA = "gpt-6.3-astra"
ASTRA_EFFORTS = ("high", "xhigh")
BUILD_EFFORT_RE = re.compile(r"(?m)^[ \t]*Build-effort:[ \t]*([^\r\n]*)")
MARKER = "<!-- review-bound v1 -->"
BUILT_BY_RE = re.compile(r"(?m)^[ \t]*Built-by:[ \t]*([^\r\n]*)")
JSON_BLOCK_RE = re.compile(r"```json\s*(\{.*?\})\s*```", re.DOTALL)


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


def load_allowlist() -> dict[str, str]:
    try:
        raw = subprocess.check_output(
            ["git", "show", "HEAD:.github/review-models.json"],
            text=True,
            stderr=subprocess.DEVNULL,
        )
    except subprocess.CalledProcessError:
        return {}
    parsed = json.loads(raw)
    models = parsed.get("models", {})
    return models if isinstance(models, dict) else {}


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


def declaration(pr, models):
    # An untrusted declaration can disqualify a mismatched receipt, never grant one.
    body = pr.get("body") or ""
    authors = [s.strip() for s in BUILT_BY_RE.findall(body)]
    efforts = [s.strip() for s in BUILD_EFFORT_RE.findall(body)]
    if len(authors) != 1 or authors[0] not in models or authors[0] == "gemini-4-neon-medium":
        return None
    if authors[0] == ASTRA or efforts:
        if len(efforts) != 1 or not supported(authors[0], efforts[0], models):
            return None
    return authors[0]


def reviewer(record, author, models):
    model = record.get("reviewer_model")
    if supported(model, record.get("effort"), models) and models[model] != models[author]:
        return models[model]
    return None


def matches(record, author, head, base):
    return (isinstance(record, dict) and record.get("author_model") == author
            and record.get("head_sha") == head and record.get("base_sha") == base
            and type(record.get("round")) is int and 1 <= record["round"] <= 3)


def nonempty(value):
    return isinstance(value, str) and bool(value.strip())


def fixed_reviews(record, number, author, models, base_tip, compare):
    """Reconcile a third-round correction. Never turn a past outcome into a vote."""
    history = record.get("rounds")
    fixes = record.get("corrections")
    final = record.get("final_reviews")
    digest = record.get("evidence_id")
    if not (type(record.get("pr_number")) is int and record["pr_number"] == number
            and record["round"] == 3 and isinstance(digest, str)
            and re.fullmatch(r"[0-9a-f]{16}(?:[0-9a-f]{48})?", digest)
            and isinstance(history, list) and len(history) == 3
            and isinstance(fixes, list) and fixes and isinstance(final, list) and len(final) == 2):
        return {}

    # These two explicit current approvals are the only votes in this route.
    votes = {}
    for review in final:
        if (not matches(review, author, record["head_sha"], record["base_sha"])
                or review["round"] != 3 or review.get("verdict") != "APPROVE"):
            return {}
        family = reviewer(review, author, models)
        if not family or family in votes:
            return {}
        votes[family] = review["reviewer_model"]

    findings = set()
    heads = []
    for index, snapshot in enumerate(history, 1):
        if not isinstance(snapshot, dict):
            return {}
        sha = snapshot.get("head_sha")
        pair = snapshot.get("reviews")
        ids = snapshot.get("findings")
        if not (type(snapshot.get("round")) is int and snapshot["round"] == index
                and isinstance(sha, str) and re.fullmatch(r"[a-f0-9]{40}", sha)
                and snapshot.get("base_sha") == record["base_sha"]
                and isinstance(pair, list) and len(pair) == 2 and all(isinstance(v, dict) for v in pair)
                and isinstance(ids, list) and all(map(nonempty, ids)) and len(set(ids)) == len(ids)):
            return {}
        technical, supplement = pair
        first = reviewer(technical, author, models)
        other = supplement.get("reviewer_model")
        # Supplementary findings may come from the builder's family. They never vote.
        if (not first or not supported(other, supplement.get("effort"), models)
                or models[other] == first
                or technical.get("verdict") not in ("APPROVE", "CHANGES", "NEEDS_EVIDENCE")
                or supplement.get("verdict") not in ("CLEAR", "FINDINGS")
                or (not ids and (technical["verdict"] != "APPROVE" or supplement["verdict"] != "CLEAR"))):
            return {}
        findings.update(ids)
        heads.append(sha)

    for fix in fixes:
        if (not isinstance(fix, dict) or not all(nonempty(fix.get(k)) for k in
                ("finding", "correction", "command", "before", "after"))
                or fix["finding"] not in findings or not fix["before"].startswith("FAIL ")
                or not fix["after"].startswith("PASS ")
                or not fix["before"][5:].strip() or not fix["after"][5:].strip()):
            return {}
        findings.remove(fix["finding"])
    if findings or heads[-1] == record["head_sha"]:
        return {}
    for sha, successor in zip(heads, heads[1:] + [record["head_sha"]]):
        if compare(base_tip, sha) != record["base_sha"] or compare(sha, successor) != sha:
            return {}
    return votes


def approvals(comments, owner, number, author, effort, models, head, base, base_tip, compare):
    votes = {}
    for comment in comments:
        if (comment.get("user") or {}).get("login") != owner:
            continue
        body = (comment.get("body") or "").lstrip()
        if not body.startswith(MARKER):
            continue
        blocks = JSON_BLOCK_RE.findall(body)
        try:
            record = json.loads(blocks[0], object_pairs_hook=unique_fields) if len(blocks) == 1 else None
        except (ValueError, RecursionError):
            record = None
        if not isinstance(record, dict):
            votes.clear()
            continue
        if not all(isinstance(record.get(k), str) and re.fullmatch(r"[a-f0-9]{40}", record[k])
                   for k in ("head_sha", "base_sha")):
            votes.clear()
            continue
        if record["head_sha"] != head or record["base_sha"] != base:
            continue
        if (not matches(record, author, head, base)
                or ("pr_number" in record and (type(record["pr_number"]) is not int or record["pr_number"] != number))
                or (effort and record.get("author_effort") != effort)
                or ("author_effort" in record and not supported(author, record["author_effort"], models))):
            votes.clear()
            continue
        if record.get("verdict") == "BUILDER_FIXED":
            votes = fixed_reviews(record, number, author, models, base_tip, compare)
            continue
        family = reviewer(record, author, models)
        if not family:
            votes.clear()
        elif record.get("verdict") == "APPROVE":
            votes[family] = record["reviewer_model"]
        else:
            votes.pop(family, None)
    return votes


def evaluate_pr(repo: str, owner: str, pr_number: int, token: str) -> int:
    url = f"https://api.github.com/repos/{repo}/pulls/{pr_number}"
    pr = gh_request(url, token)
    if not isinstance(pr, dict) or pr.get("state", "open") != "open":
        return 1
    head = pr["head"]["sha"]
    tip = pr["base"]["sha"]
    models = load_allowlist()
    author = declaration(pr, models)
    if not author:
        post_status(repo, head, token, "failure", "Unsupported or ambiguous author declaration or effort")
        return 0

    def compare(left, right):
        return resolve_merge_base(repo, left, right, token)

    try:
        base = compare(tip, head)
        if not base:
            post_status(repo, head, token, "failure", "Missing merge base")
            return 0
        comments = list_all_comments(repo, pr_number, token)
        effort = BUILD_EFFORT_RE.search(pr.get("body") or "")
        votes = approvals(comments, owner, pr_number, author, effort[1].strip() if effort else None,
                          models, head, base, tip, compare)
        if len(votes) >= 2:
            # A retarget, edit, deletion or later verdict can invalidate a slow evaluation.
            current = gh_request(url, token)
            if (any(current.get(k) != pr.get(k) for k in ("state", "head", "base", "body"))
                    or comments != list_all_comments(repo, pr_number, token)):
                votes.clear()
    except (OSError, ValueError, KeyError, TypeError):
        post_status(repo, head, token, "failure", "Review evidence unavailable")
        raise
    if len(votes) >= 2:
        post_status(repo, head, token, "success",
                    f"Approved for {head[:7]} by {', '.join(sorted(votes.values()))}")
    else:
        post_status(repo, head, token, "failure", "Need two independent current owner-recorded approvals")
    return 0


def preflight(repo, number, token, reviewers):
    """Read-only. Require an active deployed consumer and a usable owner receipt path."""
    api = f"https://api.github.com/repos/{repo}"
    owner = repo.split("/", 1)[0]
    if gh_request("https://api.github.com/user", token).get("login") != owner:
        return False
    metadata = gh_request(api, token)
    tip = gh_request(api + "/commits/" + metadata["default_branch"], token)["sha"]
    if metadata.get("archived") or subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() != tip:
        return False
    pr = gh_request(api + f"/pulls/{number}", token)
    models = load_allowlist()
    author = declaration(pr, models)
    if not author or pr.get("state") != "open" or pr.get("locked", True):
        return False
    families = set()
    for item in reviewers:
        model, _, effort = item.partition(":")
        if not supported(model, effort, models) or models[model] == models[author]:
            return False
        families.add(models[model])
    if len(reviewers) != 2 or len(families) != 2:
        return False
    head = pr["head"]["sha"]
    if not resolve_merge_base(repo, pr["base"]["sha"], head, token):
        return False
    workflow = gh_request(api + "/actions/workflows/review-bound.yml", token)
    if workflow.get("state") != "active":
        return False
    statuses = gh_request(api + f"/commits/{head}/statuses?per_page=100", token)
    status = next((s for s in statuses if s.get("context") == "review-bound"), {})
    prefix = f"https://github.com/{repo}/actions/runs/"
    run_id = (status.get("target_url") or "").removeprefix(prefix)
    if (not run_id.isdecimal() or status.get("target_url") != prefix + run_id
            or (status.get("creator") or {}).get("login") != "github-actions[bot]"
            or status.get("state") not in ("success", "failure")):
        return False
    run = gh_request(api + "/actions/runs/" + run_id, token)
    return (run.get("workflow_id") == workflow["id"] and run.get("head_sha") == tip
            and run.get("event") in ("workflow_run", "issue_comment")
            and run.get("conclusion") == "success"
            and isinstance(gh_request(api + f"/issues/{number}/comments?per_page=1", token), list))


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
        if pr_number_raw.isdecimal() and preflight(repo, int(pr_number_raw), token, preflight_reviewers):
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

    for pr_number in pr_numbers:
        rc = evaluate_pr(repo, owner, pr_number, token)
        if rc != 0:
            return rc
    return 0


if __name__ == "__main__":
    if sys.argv[1:2] == ["--preflight"]:
        raise SystemExit(evaluate(preflight_reviewers=sys.argv[2:]))
    if sys.argv[1:] not in ([], ["--resolve-only"]):
        raise SystemExit("Unknown review-bound command")
    raise SystemExit(evaluate(resolve_only=bool(sys.argv[1:])))
