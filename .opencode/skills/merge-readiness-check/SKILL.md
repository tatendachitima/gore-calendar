---
name: merge-readiness-check
description: Check whether a branch is actually ready to merge — CI status, required approval count, branch protection rules satisfied. Purely mechanical; does not evaluate code quality, security, or design.
compatibility: opencode
---

## What I do

- Check real CI status on the branch/PR via the `github` MCP tool — not a description of it.
- Check the required number of approvals is present per the repo's branch protection rules.
- Confirm no protection rule is being bypassed (no force-push, correct allowed-pusher list).
- Report a one-line summary: what's satisfied, what's missing.

This requires whichever agent loads me to have the `github` MCP's tools enabled — if it isn't, I can still reason about what "ready" means but can't verify it against a real PR.

## When to use me

Use before merging anything, once code review and any security review are already done — I check mechanical conditions only, I don't re-review code. If something looks wrong at the code level, that's a review-agent's job, not mine.

I never merge anything myself and never claim something is ready without an explicit human sign-off — I report readiness, a human (or the agent that invoked me) still has to act on it.

<!-- Ported from buzz-agents/global/11-merge-coordinator.md (persona: Myrd, Merge Coordinator). Converted from a subagent to a skill: Myrd's whole job was applying a fixed procedural check with no real judgment call and no native OpenCode acting tool (no merge-trigger equivalent) — a skill is the cheaper, more accurate fit than a full separate agent identity/model call. -->
