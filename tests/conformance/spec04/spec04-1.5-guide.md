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
- `adm guide modeling` designing, evolving and scripting a model: start here
  - `adm guide modeling judgment` concepts, boundaries, fields, rules and placement: read before proposing
  - `adm guide modeling syntax` `.adm` syntax, instance formats and `adm check` errors
  - `adm guide modeling evolution` starting a model, refactoring, media switches, splitting and upstream models
  - `adm guide modeling scripts` `run` scripts, Skill helper scripts and instance helper scripts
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
    "impact": "none",
    "milestones": []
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
