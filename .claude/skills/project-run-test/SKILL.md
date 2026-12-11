---
name: project-run-test
description: Install, run, seed and test this project with its exact commands. Use when setting it up, starting it, or running its tests, lint or build.
---
<!-- ai-dotfiles:project-skill. Generated from the project files and memory bank; rewritten when they change. Delete this line to keep your edits. -->

# Run and test this project

Commands read from the project's own files. Run them from the project root.

Install:
- dependencies: `bun install`

Run:
- dev: `bun run dev`

Test and check:
- check: `bun run check`
- build: `bun run build`

Scripts, test setup and CI: `.harness/memory/bank/02-stack.md`.
Known pitfalls: `.harness/memory/bank/06-gotchas.md`.
