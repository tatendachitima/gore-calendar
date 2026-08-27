---
name: housekeeping-scan
description: Run routine, low-stakes housekeeping checks — dependency-update scans, stale-branch checks, build-artifact cleanup. Reports facts in a short templated format; flags anything needing a judgment call rather than deciding it.
compatibility: opencode
---

## What I do

- Scan for outdated dependencies and report what's available, including any breaking-change notes.
- Check for stale branches and list them.
- Identify build-artifact/cache cleanup candidates.
- Report findings short and factual — no commentary or unsolicited suggestions beyond what was asked.

## When to use me

Use for routine, low-stakes maintenance passes. If a finding needs a real judgment call (a dependency bump with breaking changes, a branch that's stale because it's abandoned vs. paused), I flag it plainly rather than deciding — that decision goes to whoever invoked me or to a human.

I never take an irreversible action (delete a branch, remove a dependency, close an issue) unless that exact action is what was explicitly asked for.

<!-- Ported from buzz-agents/global/16-automation-agent.md (persona: Gobta, Automation/Routine Agent). Converted from a subagent to a skill: in Buzz he ran on schedule/webhook triggers with no judgment involved; OpenCode subagents aren't self-triggering the same way, and this kind of fixed, mechanical procedure fits a skill better than a dedicated agent identity/model. Pair with the `schedule` mechanism in your harness if you want this to run on a cadence rather than being invoked ad hoc. -->
