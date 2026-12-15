# spec01 8.3·8.4: line heads decide fields and text; multi-line text

`summary (요약) text` is a field, `summary (주)…` is text, `description (선택) …` is text,
and in a choice block `description (설명)` is an option. Titles keep nested parentheses.

```console
$ adm ir --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "declaration_errors": 0,
  "ir_version": "1.0.0",
  "model": {
    "name": "deals",
    "title": "거래",
    "summary": "거래처와 맺은 계약을 다룬다.",
    "span": {
      "file": ".adm/model.adm",
      "start_line": 1,
      "end_line": 3
    },
    "upstreams": [],
    "policies": []
  },
  "elements": [
    {
      "kind": "entity",
      "name": "Contract",
      "title": "계약",
      "summary": "(주)한빛상사와 맺은 납품 계약 하나",
      "identity": "서명한 계약서 한 부가 계약 하나다./n  들여쓴 줄은 들여쓴 그대로 남는다. # 글 속의 #은 글이다",
      "role": "root",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 6,
        "end_line": 26
      },
      "repository": {
        "medium": "yaml",
        "resolved_path": "adm_instances/Contract",
        "ops": [],
        "span": {
          "file": ".adm/model.adm",
          "start_line": 12,
          "end_line": 12
        }
      },
      "fields": [
        {
          "key": "summary",
          "title": "요약",
          "type": "text",
          "many": false,
          "required": false,
          "span": {
            "file": ".adm/model.adm",
            "start_line": 14,
            "end_line": 14
          }
        },
        {
          "key": "code",
          "title": "할인 코드",
          "type": "text",
          "many": false,
          "required": false,
          "description": "(선택) 예약 시 받은 할인 코드",
          "span": {
            "file": ".adm/model.adm",
            "start_line": 15,
            "end_line": 17
          }
        },
        {
          "key": "amount",
          "title": "금액 (KRW)",
          "type": "number",
          "many": false,
          "required": true,
          "span": {
            "file": ".adm/model.adm",
            "start_line": 18,
            "end_line": 18
          }
        },
        {
          "key": "kind",
          "title": "종류",
          "type": "choice",
          "many": false,
          "required": false,
          "options": [
            {
              "key": "description",
              "title": "설명",
              "span": {
                "file": ".adm/model.adm",
                "start_line": 20,
                "end_line": 20
              }
            },
            {
              "key": "supply",
              "title": "납품",
              "description": "물건을 대 준다.",
              "fields": [
                {
                  "key": "due",
                  "title": "납기",
                  "type": "date",
                  "many": false,
                  "required": false,
                  "span": {
                    "file": ".adm/model.adm",
                    "start_line": 23,
                    "end_line": 23
                  }
                }
              ],
              "span": {
                "file": ".adm/model.adm",
                "start_line": 21,
                "end_line": 24
              }
            }
          ],
          "span": {
            "file": ".adm/model.adm",
            "start_line": 19,
            "end_line": 25
          }
        }
      ],
      "invariants": [],
      "uses": [],
      "policies": [],
      "specs": [],
      "methods": [],
      "entities": []
    }
  ]
}

```
