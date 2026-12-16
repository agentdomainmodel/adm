# spec04 2.4 (D108): evidence lines follow the matched place

Places compare by path segment (`Day/day-10` is not inside `Day/day-1`), and each group of structured
conditions keeps the place it matched, so a satisfied condition is never shown as `(absent)`. Candidates are narrowed on letters lowercased one
by one, so a word-final capital sigma (`ΟΣ` in `ΟΣΑ`) is not lost.

`````console
$ adm search Trip --where "Day.plan = 한라산"
→ model root [CWD] (found from cwd)
→ 1 match
Trip/jeju › Day/day-1 · adm_instances/Trip/jeju.yaml
  Day/day-1 › plan: 한라산

$ adm search Trip --where "Day.plan = 한라산" --where "travelers.name = 박둘"
→ model root [CWD] (found from cwd)
→ 1 match
Trip/jeju › Day/day-1 · adm_instances/Trip/jeju.yaml
  Day/day-1 › plan: 한라산
  travelers[1] › name: 박둘

$ adm search Trip --pattern ΟΣ --case-sensitive
→ model root [CWD] (found from cwd)
→ 1 match
Trip/greek · adm_instances/Trip/greek.yaml
  name: ΟΣΑ 여행

$ adm search Trip --pattern ος
→ model root [CWD] (found from cwd)
→ 1 match
Trip/greek · adm_instances/Trip/greek.yaml
  name: ΟΣΑ 여행

`````
