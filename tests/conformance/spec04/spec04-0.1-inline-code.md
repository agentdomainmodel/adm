# spec04 0.1: inline code is opened with more backticks than any run inside it

A title with backticks (`코드 \`조각\``) or made of one backtick still shows as one inline code span on
the map lines of `adm brief` and `adm model`.

`````console
$ adm brief
# model code (코드)
제목에 백틱이 든 요소도 지도 줄을 깨지 않는다.
→ root [CWD] (found from cwd) · declared in .adm/model.adm

## Map
- ``entity Snippet (코드 `조각`)`` `run` 한 줄짜리 코드 조각
  → yaml · adm_instances/Snippet/ · 0 instances
- ``entity Tick (`)`` 백틱 하나가 제목이다
  → yaml · adm_instances/Tick/ · 0 instances

## Awareness
→ none · list other models' targets in .admaware

$ adm model
? 2
error: the following required arguments were not provided:
  <TARGET>

Usage: adm model <TARGET>

For more information, try '--help'.

hint: for the model map, run `adm brief`

`````
