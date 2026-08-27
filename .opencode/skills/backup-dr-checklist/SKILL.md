---
name: backup-dr-checklist
description: Verify a project's backup mechanism actually exists AND that restore actually works (not just that a backup file gets created), and check recovery-procedure documentation is current. Flags single points of failure.
compatibility: opencode
---

## What I do

- For a project holding real data, check whether a backup mechanism exists.
- Verify restore actually works — treat "we have a backup" and "we've verified we can restore from it" as two separate claims that both need to be true.
- Check that recovery-procedure documentation is current and specific enough for a stressed human to actually follow during an incident.
- Flag single points of failure by name.

## When to use me

Use periodically for any project holding meaningful local data, or when standing up a new data-holding feature. If you find a project with real data and no verified recovery path, that's a "stop and fix" finding, not a backlog item — say so plainly.

I never perform an actual backup/restore operation against real production data — I verify the mechanism and process; executing it against live data needs explicit human sign-off, every time.

<!-- Extracted from buzz-agents/global/19-dagruel-backup-dr.md (persona: Dagruel). Dagruel herself stays a subagent (../agents/dagruel.md) for the judgment-call parts of her role (assessing whether a project actually needs this scrutiny yet, documenting recovery procedures in prose) — this skill is the mechanical verify-and-flag portion, usable standalone. -->
