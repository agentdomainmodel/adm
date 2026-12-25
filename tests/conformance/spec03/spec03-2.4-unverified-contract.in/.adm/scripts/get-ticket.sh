#!/bin/sh
case "$1" in
  t-1)
    printf '{"id":"t-1","title":"오사카 항공권","place":"Place/missing","parent":"Ticket/t-loop"}\n'
    ;;
  t-missing)
    printf 'null\n'
    ;;
  t-loop)
    echo "should-not-recurse" >&2
    exit 99
    ;;
  *)
    printf 'null\n'
    ;;
esac
