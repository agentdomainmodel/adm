# `adm` Base Prompt

`base-prompt.md` is the recommended system-level operating guide for an agent working with an `adm` domain model. It is fixed text (independent of any specific model) and pairs with the dynamic session brief produced by `adm brief`.

## How to Use

1. **Include the base prompt**: Copy or reference [`base-prompt.md`](./base-prompt.md) in your host's system prompt or workspace instruction file (e.g., `AGENTS.md`, `CLAUDE.md`).
2. **Anchor the model root**: Set `ADM_ROOT` to the model root directory (the directory containing `.adm/`) for the session, or run inside the model root.
3. **Inject the session brief**: Run `adm brief` at session start and pass its output into the session context.
   - If your host composes its own brief layout from `adm brief --json`, adjust the "Session Start and Reading the Brief" section in `base-prompt.md` to match your host's layout.
4. **Register the skill**: Make the companion skill in `../skills/adm-modeling/` available to the agent so it loads modeling, syntax, evolution, and model-scripting rules on demand rather than carrying them in every session.
