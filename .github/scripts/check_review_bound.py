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
BUILD_EFFORT_RE = re.compile(r"(?m)^Build-effort:[ \t]*([^\r\n]*)")
MARKER = "<!-- review-bound v1 -->"
BUILT_BY_RE = re.compile(r"(?m)^Built-by:[ \t]*([^\r\n]*)")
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


def load_allowlist(base_ref: str) -> dict[str, str]:
    try:
        raw = subprocess.check_output(
            ["git", "show", f"origin/{base_ref}:.github/review-models.json"],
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
        if not isinstance(batch, list) or not batch:
            break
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
    gh_request(url, token, method="POST", payload=payload)


def evaluate_pr(repo: str, owner: str, pr_number: int, token: str) -> int:
    pr = gh_request(f"https://api.github.com/repos/{repo}/pulls/{pr_number}", token)
    if not isinstance(pr, dict):
        return 1

    head_sha = pr["head"]["sha"]
    base_ref = pr["base"]["ref"]
    base_sha = pr["base"]["sha"]
    body = pr.get("body") or ""

    allowlist = load_allowlist(base_ref)
    if not allowlist:
        post_status(repo, head_sha, token, "failure", "Missing .github/review-models.json on base branch")
        return 0

    # Count declarations before resolving the family, even when an extra
    # line is blank, malformed or repeats the same identifier.
    authors = BUILT_BY_RE.findall(body)
    if len(authors) != 1 or not authors[0].strip():
        post_status(repo, head_sha, token, "failure", "PR body needs exactly one 'Built-by: <model>' line")
        return 0

    author_model = authors[0].strip()
    author_family = allowlist.get(author_model)
    if not author_family:
        post_status(repo, head_sha, token, "failure", f"Author model '{author_model}' not in allowlist")
        return 0

    if author_model == ASTRA:
        efforts = BUILD_EFFORT_RE.findall(body)
        if len(efforts) != 1 or efforts[0].strip() not in ASTRA_EFFORTS:
            post_status(repo, head_sha, token, "failure", "Astra requires one Build-effort: high or xhigh line")
            return 0

    merge_base_sha = resolve_merge_base(repo, base_sha, head_sha, token)
    if not merge_base_sha:
        post_status(repo, head_sha, token, "failure", "Could not resolve PR merge-base commit")
        return 0

    comments = list_all_comments(repo, pr_number, token)
    latest_by_family: dict[str, tuple[str, str]] = {}

    for comment in comments:
        login = (comment.get("user") or {}).get("login", "")
        if login != owner:
            continue
        cbody = (comment.get("body") or "").lstrip()
        if not cbody.startswith(MARKER):
            continue
        match = JSON_BLOCK_RE.search(cbody)
        if not match:
            continue
        try:
            rec = json.loads(match.group(1))
        except json.JSONDecodeError:
            continue
        if rec.get("head_sha") != head_sha:
            continue
        if rec.get("base_sha") != merge_base_sha:
            continue
        round_num = rec.get("round")
        if isinstance(round_num, bool) or not isinstance(round_num, int) or round_num < 1:
            continue
        if rec.get("author_model") != author_model:
            continue
        reviewer_model = rec.get("reviewer_model")
        reviewer_family = allowlist.get(reviewer_model) if isinstance(reviewer_model, str) else None
        if not reviewer_family or reviewer_family == author_family:
            continue
        verdict = rec.get("verdict")
        # A later, insufficient review must not leave an older approval active.
        if reviewer_model == ASTRA and rec.get("effort") not in ASTRA_EFFORTS:
            latest_by_family.pop(reviewer_family, None)
            continue
        if isinstance(verdict, str):
            latest_by_family[reviewer_family] = (verdict, reviewer_model)

    approvals_by_family = {
        fam: model for fam, (verdict, model) in latest_by_family.items() if verdict == "APPROVE"
    }

    if len(approvals_by_family) >= 2:
        models = ", ".join(sorted(approvals_by_family.values()))
        msg = f"Approved for {head_sha[:7]} by {models}"
        post_status(repo, head_sha, token, "success", msg)
        print(f"PASS: {msg}")
    else:
        have = ", ".join(sorted(approvals_by_family.values())) or "none"
        msg = f"Need 2 cross-family APPROVEs on {head_sha[:7]} (have {len(approvals_by_family)}: {have})"
        post_status(repo, head_sha, token, "failure", msg)
        print(f"PENDING: {msg}")
    return 0


def resolve_target_pr_numbers(repo: str, pr_number_raw: str, head_sha: str, token: str) -> list[int]:
    if pr_number_raw:
        return [int(pr_number_raw)]
    if head_sha:
        return resolve_pr_numbers_for_head(repo, head_sha, token)
    return []


def evaluate(resolve_only: bool = False) -> int:
    token = os.environ.get("GITHUB_TOKEN", "")
    repo = os.environ.get("GITHUB_REPOSITORY", "")
    pr_number_raw = os.environ.get("PR_NUMBER", "").strip()
    head_sha = os.environ.get("HEAD_SHA", "").strip()
    if not token or not repo or (not pr_number_raw and not head_sha):
        print("Missing GITHUB_TOKEN, GITHUB_REPOSITORY, or PR_NUMBER/HEAD_SHA", file=sys.stderr)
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
    raise SystemExit(evaluate(resolve_only="--resolve-only" in sys.argv[1:]))
