<!-- adm:begin r1 -->
## adm

This folder keeps its domain model with `adm`. Before other work in a session, and again whenever adm's working rules are no longer in your context (for example after compaction), run `adm brief --with-rules` and follow the rules it prints. If there is no model here yet, run `adm guide modeling` and design the first one with the user.

- Never add undeclared fields to instances; record only the settled present state, never history or guesses.
- Before working with an Entity or the real thing its instance stands for, run `adm model <Entity>`.
- After editing an instance, run `adm check <Entity>/<id>`; after changing declarations, run `adm check`.
- When the work turns to how it should be modeled, run `adm guide modeling` first.
<!-- adm:end -->

# My project

Keep this text.
