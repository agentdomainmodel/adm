# Global `--root` flag

`--root <path>` selects the target model explicitly before or after the subcommand, overrides `cwd`
and `ADM_ROOT`, passes trailing flags after `<target>` through to `adm run`, fails without falling
back when missing, and is rejected on non-model commands.

```console
$ adm --root other brief
# model other-model (다른 모델)
--root로 지정한 다른 모델.
→ root [CWD]/other (explicit) · declared in .adm/model.adm

## Map
- `entity Note (메모)` 메모 한 건.
  → yaml · adm_instances/Note/ · 1 instance
- `service echo-args (인자 출력)`
  → run · adm run echo-args · 받은 인자와 모델 이름을 그대로 출력한다.

## Awareness
→ none · list other models' targets in .admaware

```

```console
$ adm brief --root other
# model other-model (다른 모델)
--root로 지정한 다른 모델.
→ root [CWD]/other (explicit) · declared in .adm/model.adm

## Map
- `entity Note (메모)` 메모 한 건.
  → yaml · adm_instances/Note/ · 1 instance
- `service echo-args (인자 출력)`
  → run · adm run echo-args · 받은 인자와 모델 이름을 그대로 출력한다.

## Awareness
→ none · list other models' targets in .admaware

```

```console
$ adm --root other search Note
→ 1 match
Note/a · adm_instances/Note/a.yaml

```

```console
$ adm --root other run echo-args --root child-arg
root=other args=--root child-arg

```

```console
$ adm run --root other echo-args -- --root child-arg
root=other args=--root child-arg

```

```console
$ adm --root missing brief
? 2
error no-model-root --root points at [CWD]/missing, which has no .adm/

```

```console
$ adm --root other prompt
? 2
error invalid-argument `adm prompt` does not take `--root`

```

```console
$ adm --root other guide --json
? 2
{
  "error": {
    "code": "invalid-argument",
    "message": "`adm guide` does not take `--root`"
  }
}

```

```console
$ adm --root other init
? 2
error invalid-argument `adm init` does not take `--root`

```

```console
$ adm --root other serve
? 2
error invalid-argument `adm serve` does not take `--root`

```
