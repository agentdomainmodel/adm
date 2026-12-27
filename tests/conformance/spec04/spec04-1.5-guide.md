# spec04 1.5: base prompt and on-demand guides ship inside the binary

`adm prompt` and `adm guide` need no model root. `adm prompt` prints the static base working rules
for hosts and plugins to inject at session start. `adm guide` lists and opens only on-demand guides
(`modeling` and `upgrade`); `rules` is no longer a guide topic.

```console
$ adm prompt
# Working with `adm` (Agent Domain Model)
...

$ adm prompt --json
{
  "adm_version": "[..]",
  "text": "[..]"
}

$ adm guide
# adm guides
- `adm guide modeling` designing, reviewing, evolving, revising, scripting and bundling a model: start here
  - `adm guide modeling evolution` work closure, starting and reviewing a model, bidirectional evolution and splitting models
  - `adm guide modeling judgment` concepts, boundaries, detail-slot cost discipline, fields, rules and placement: read before proposing
  - `adm guide modeling revision` revising models with existing instances, meaning-based migration and lossless built-in media switches
  - `adm guide modeling syntax` `.adm` syntax, `.admaware`, instance formats and `adm check` diagnostics
  - `adm guide modeling scripts` `run` scripts, Skill helper scripts and instance helper scripts
  - `adm guide modeling bundle` authoring, verifying, adopting and updating shareable Model Bundles
- `adm guide upgrade` upgrading an existing model to a newer adm version (meaning-preserving vs meaning-changing tracks)

$ adm guide rules
? 1
→ no guide rules · adm guide

$ adm guide modeling
# Domain Modeling with `adm`
...

$ adm guide modeling judgment
# `adm` Domain Modeling Judgment
...

$ adm guide modeling revision
# Model Revision, Migration, and Media Transitions
...

$ adm guide modeling bundle
# Model Bundles: Authoring, Adopting, and Updating
...

$ adm guide upgrade
# Upgrading an `adm` Model
...

$ adm guide --json
{
  "kind": "list",
  "adm_version": "[..]",
  "guides": [
...

$ adm guide upgrade --from 0.1.0 --json
{
  "kind": "guide",
  "adm_version": "[..]",
  "topic": "upgrade",
  "summary": "upgrading an existing model to a newer adm version (meaning-preserving vs meaning-changing tracks)",
  "text": "[..]",
  "upgrade": {
    "from": "0.1.0",
    "impact": "meaning_changing",
    "milestones": [
      {
        "version": "0.2.0",
        "track": "meaning_changing",
        "summary": "Independent models (.admaware + --root replacing upstream/use/cross-model ref), 2-tier Policy scope, container-existence where semantics, and --field -> --in",
        "diagnostic_codes": [
          "removed-upstream",
          "removed-use",
          "removed-shared-policy",
          "removed-cross-model-ref",
          "reserved-key",
          "where-invalid"
        ]
      }
    ]
  }
}

$ adm guide upgrade --from 9.9.9 --json
? 2
{
  "error": {
    "code": "invalid-argument",
    "message": "[..]"
  }
}

$ adm guide modeling nosuch
? 1
→ no guide modeling nosuch · adm guide

$ adm guide nosuch
? 1
→ no guide nosuch · adm guide

```
