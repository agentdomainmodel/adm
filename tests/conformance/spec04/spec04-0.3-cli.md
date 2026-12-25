# spec04 0.3: common conventions

Found from the working directory: the first text line names the root. With `--json`, an argument the
command line cannot take (a missing address, an unknown value, a flag the command does not have) is an
`invalid-argument` error document (D121).

```console
$ adm check
→ model root [CWD] (found from cwd)
→ 0 errors, 0 warnings

$ adm check --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "diagnostics": [],
  "errors": 0,
  "warnings": 0,
  "notes": []
}

$ adm nosuch
? 2
error: unrecognized subcommand 'nosuch'

Usage: adm [OPTIONS] <COMMAND>

For more information, try '--help'.

$ adm read --json
? 2
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "invalid-argument",
    "message": "the following required arguments were not provided: <ADDRESS>"
  }
}

$ adm search --sort nope --json
? 2
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "invalid-argument",
    "message": "invalid value 'nope' for '--sort <SORT>': --sort takes updated, id or relevance, not `nope`"
  }
}

$ adm export Trip --json
? 2
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "invalid-argument",
    "message": "unexpected argument '--json' found"
  }
}

```
