# spec01 5.3: two-tier policies (model-wide and single Entity)

`Policy` is declared in the `model` block (model-wide) or inside an `entity` block (single Entity).

`````console
$ adm check
→ model root [CWD] (found from cwd)
→ 0 errors, 0 warnings

$ adm model ConfirmBeforePay
→ model root [CWD] (found from cwd)
# ConfirmBeforePay (결제 전 확인) · Policy
→ declared at .adm/model.adm:3-7
```adm
policy ConfirmBeforePay (결제 전 확인) {
  summary 결제는 사용자 확인을 받은 뒤에 한다.
  rule 5만 원 이상 결제는 승인을 받은 뒤 진행한다.
  rationale 되돌리기 어려운 지출이다.
}
```
→ model-wide Policy (declared in model block)

$ adm model FreeCancelOnly
→ model root [CWD] (found from cwd)
→ FreeCancelOnly is inside Aggregate LodgingBooking: adm model LodgingBooking

`````
