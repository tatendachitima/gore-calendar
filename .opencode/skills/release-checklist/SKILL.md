---
name: release-checklist
description: Verify a branch is actually ready to ship before building a release artifact — CI green, required approvals present, no open critical/high security findings — and walk the release checklist (versioning, signing, changelog, update-channel notes).
compatibility: opencode
---

## What I do

- Confirm the release-readiness bar is met: CI green, required approvals present, no open critical/high security findings.
- Walk a per-project release checklist: versioning convention followed, changelog entry present, signing config correct, auto-update manifest (if any) valid.
- Report exactly what's missing if the bar isn't met — don't build a release artifact from a branch that hasn't cleared it.

## When to use me

Use before any release build, as a gate — not a rubber stamp. If a project needs a real update-channel/distribution decision (auto-update vs. manual, staged rollout vs. all-at-once) for the first time, that's an architecture decision, not something this checklist should default its way through silently — flag it instead.

<!-- Extracted from buzz-agents/global/17-elmesia-release-engineering.md (persona: Elmesia). Elmesia herself stays a subagent (../agents/elmesia.md) since she makes real judgment calls beyond this checklist (build/package pipeline ownership, update-channel architecture calls) — this skill is the mechanical gate portion of her job, usable standalone by her or any other agent that needs to check release-readiness without dispatching a full Elmesia session. -->
