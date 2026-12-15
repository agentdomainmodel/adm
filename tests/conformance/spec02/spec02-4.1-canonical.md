# spec02 4.1: one canonical form for every medium

The same instance written in `yaml`, `markdown` and `jsonl` reads as the same canonical data.

`````console
$ adm check
→ model root [CWD] (found from cwd)
→ 0 errors, 0 warnings

$ adm read TripY/osaka --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "TripY/osaka",
  "entity": "TripY",
  "title": "여행 yaml",
  "medium": "yaml",
  "source": {
    "file": "adm_instances/TripY/osaka.yaml"
  },
  "modified": "[..]",
  "depth": {
    "shown": 1,
    "max": 1
  },
  "data": {
    "name": "오사카",
    "notes": "첫 줄/n둘째 줄",
    "budget": 2000000,
    "travelers": [
      {
        "name": "김하나"
      }
    ],
    "Day": {
      "day-1": {
        "date": "2026-05-03"
      }
    }
  },
  "collapsed": {},
  "truncated": []
}

$ adm read TripM/osaka --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "TripM/osaka",
  "entity": "TripM",
  "title": "여행 markdown",
  "medium": "markdown",
  "source": {
    "file": "adm_instances/TripM/osaka.md"
  },
  "modified": "[..]",
  "depth": {
    "shown": 1,
    "max": 1
  },
  "data": {
    "name": "오사카",
    "notes": "첫 줄/n둘째 줄",
    "budget": 2000000,
    "travelers": [
      {
        "name": "김하나"
      }
    ],
    "Day": {
      "day-1": {
        "date": "2026-05-03"
      }
    }
  },
  "collapsed": {},
  "truncated": []
}

$ adm read TripJ/osaka --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "TripJ/osaka",
  "entity": "TripJ",
  "title": "여행 jsonl",
  "medium": "jsonl",
  "source": {
    "file": "adm_instances/TripJ.jsonl",
    "line": 1
  },
  "depth": {
    "shown": 1,
    "max": 1
  },
  "data": {
    "name": "오사카",
    "notes": "첫 줄/n둘째 줄",
    "budget": 2000000,
    "travelers": [
      {
        "name": "김하나"
      }
    ],
    "Day": {
      "day-1": {
        "date": "2026-05-03"
      }
    }
  },
  "collapsed": {},
  "truncated": []
}

`````
