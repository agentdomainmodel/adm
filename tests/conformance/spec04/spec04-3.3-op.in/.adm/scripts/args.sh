#!/bin/sh
# Shows how arguments arrive: one per line.
echo "argc=$#"
for a in "$@"; do echo "[$a]"; done
