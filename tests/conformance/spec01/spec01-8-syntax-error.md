# spec01 8: a syntax error stops the parse

`adm check` reports the syntax error as a problem (exit 1); other commands cannot read the model (exit 2, `spec/04` 0.3).

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:10:3 syntax-error unexpected `amount` in an entity block: expected a field `<key> (<title>) <type>` or summary, identity, repository, invariant, use, policy, spec, method, entity
→ instance checks skipped: declaration errors
→ 1 error, 0 warnings

$ adm ir
? 2
error syntax-error .adm/model.adm:10:3 unexpected `amount` in an entity block: expected a field `<key> (<title>) <type>` or summary, identity, repository, invariant, use, policy, spec, method, entity · run adm check

```
