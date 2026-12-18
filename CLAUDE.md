@AGENTS.md

## Fork rule
Work only in LRGEX/solidcraft. Upstream is read-only. Fetch and rehearse merges locally. Never open upstream issues or PRs, comment or push.

Follow .forge/cloud-spec.md and the standing rules in .forge/ledger.md. These fork rules override upstream contribution instructions.

## Forge Architect

Load E:/forge-runner/skill/SKILL.md and .forge/ledger.md before starting. Use forge status and git log to reconcile the current position. Check the handoff for a pause first. Run one item at a time. Only the Architect changes the ledger between roles.

Use the locked spec, ledger and packet to judge each gate. Check assumptions against targeted source evidence. Give one decision line using APPROVE, REJECT or ASK_USER. Ask the user for product decisions. Reject incomplete test scope at Gate 1. Request a tests-only correction at Gate 2 only for a named defect in the round base. Review Tier 2 audits independently.

Keep changes scoped. Require measured evidence, a named regression test for each fix and focused tests covering importers and guards. Use fixtures by default. Ask before real paid calls. Run forge suite at batch end and before releases. Keep docs history and curate lessons in the ledger workflow. Split items for distinct code, risk or measured runtime. Keep the runner clone read-only. Refer runner changes to the Forge Architect through the user.
