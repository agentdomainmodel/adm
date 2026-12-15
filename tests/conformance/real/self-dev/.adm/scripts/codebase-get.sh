#!/bin/sh
# Codebase.get: 저장소 이름 하나를 받아 정본 JSON(path, stack)을 낸다. 모르는 이름이면 null.
if [ "$#" -ne 1 ]; then
  echo "usage: codebase-get.sh <id>" >&2
  exit 2
fi
case "$1" in
  agent-home)
    printf '%s\n' '{"path":"/home/agent/Developer/projects/agent-home","stack":"TypeScript·Bun"}'
    ;;
  adm)
    printf '%s\n' '{"path":"/home/agent/Developer/projects/adm","stack":"Rust·cargo"}'
    ;;
  *)
    printf '%s\n' 'null'
    ;;
esac
