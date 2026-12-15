#!/bin/sh
# After `TRYCMD=overwrite cargo test`: replace values that change per checkout (file modification times) with wildcards.
cd "$(dirname "$0")" || exit 1
find . -name '*.md' -not -path '*.in/*' -o -name '*.stdout' -not -path '*.in/*' | while read -r f; do
  sed -i.bak -E 's/"modified": "[^"]*"/"modified": "[..]"/; s/modified [0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2} ·/modified [..] ·/' "$f" && rm -f "$f.bak"
done
