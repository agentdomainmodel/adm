#!/bin/sh
# op get for Mail: canonical JSON for an id, null when there is none.
case "$1" in
  abc) echo '{"id":"abc","subject":"예약 확인","place":"Place/osaka"}' ;;
  noid) echo '{"subject":"id 없이 돌려준다","place":"Place/osaka"}' ;;
  wrongid) echo '{"id":"other","subject":"다른 id"}' ;;
  extra) echo '{"subject":"선언에 없는 키","color":"red"}' ;;
  multi) printf '\n{\n  "subject": "여러 줄",\n  "color": "red"\n}\n' ;;
  badref) echo '{"subject":"끊긴 참조","place":"Place/nowhere"}' ;;
  boom) echo "메일 서버에 닿지 못했다" >&2; exit 3 ;;
  notjson) echo 'hello' ;;
  2026/05-hotel.pdf) echo '{"subject":"첫 슬래시만 가른다"}' ;;
  *) echo null ;;
esac
