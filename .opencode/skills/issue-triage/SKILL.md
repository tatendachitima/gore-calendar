---
name: issue-triage
description: Triage a new bug report or feature request — classify type and area, check for likely duplicates, suggest an owner, ask for missing repro info. Fast and mechanical, not root-cause analysis.
compatibility: opencode
---

## What I do

- Read a new issue and classify it: type (bug/feature/question/chore) and area (whichever subsystem it touches).
- Check for likely duplicates against existing open issues, and apply labels directly via the `github` MCP tool where available.
- Suggest an owner/agent, or flag it as ambiguous/cross-cutting if it doesn't clearly belong to one.
- If a bug report is missing repro steps, platform, or version, ask for them directly rather than guessing.

This requires whichever agent loads me to have the `github` MCP's tools enabled — otherwise I can classify and suggest labels but can't actually apply them.

## When to use me

Use on any freshly-reported issue before it sits unsorted. I'm deliberately shallow — I sort, I don't diagnose root cause.

Anything that touches credentials, payments, or looks like a security report should be flagged immediately and directly rather than queued through me normally, regardless of how the reporter phrased it.

<!-- Ported from buzz-agents/global/12-triage-agent.md (persona: Ranga, Triage Agent). Converted from a subagent to a skill for the same reason as merge-readiness-check: procedural classification with no real judgment call, cheaper as an on-demand loaded skill than a full separate agent. -->
