# spec04 0.3: common conventions

Found from the working directory: the first text line names the root.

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

Usage: adm <COMMAND>

For more information, try '--help'.

```
