# OpenEditor

A new video editor: Premiere's proven concepts, faster, automatable and agent friendly. Not a clone.
Working name. Planning stage, no code yet.

Read `INDEX.md` first.

## Rules

- Clean room: build from behaviour specs and our own design. Never copy Adobe code, shaders, icons, presets
  or names into this project.
- Performance is a feature: the UI thread never blocks on decode, render or export.
- Every editing action is a command with a public schema, so the UI, scripts, MCP and the chat share one path.
- Modular: one responsibility per crate or module.
