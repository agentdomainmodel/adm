//! Symmetric activities (`spec/01` 5.5, `spec/04` 1.2 · 2.1 · 3.1 · 3.3):
//! `op`, `method` and `service` all share `{ description | run | skill }` and `adm run`.

mod common;

use adm_core::command::{Anchor, Context, brief, check, impact, modelview, read, run};

#[test]
fn symmetric_activities_across_op_method_service_and_upstream() {
    let s = common::Scratch::new("symmetric-activities");
    let up = s.path().join("home");
    let app = s.path().join("app");
    std::fs::create_dir_all(up.join(".adm/scripts")).expect("dir");
    std::fs::create_dir_all(up.join(".adm/skills/fetch-mail")).expect("dir");
    std::fs::create_dir_all(app.join(".adm/scripts")).expect("dir");
    std::fs::create_dir_all(app.join(".adm/skills/search-mail")).expect("dir");

    std::fs::write(up.join(".adm/scripts/where.sh"), "printf '%s|%s' \"$(basename \"$ADM_ROOT\")\" \"$(basename \"$PWD\")\"\n")
        .expect("script");
    std::fs::write(app.join(".adm/scripts/where.sh"), "printf '%s|%s' \"$(basename \"$ADM_ROOT\")\" \"$(basename \"$PWD\")\"\n")
        .expect("script");
    std::fs::write(up.join(".adm/skills/fetch-mail/SKILL.md"), "---\nname: fetch-mail\ndescription: Fetch one email by ID.\n---\nSteps.\n")
        .expect("skill");
    std::fs::write(
        app.join(".adm/skills/search-mail/SKILL.md"),
        "---\nname: search-mail\ndescription: Search emails with complex filters.\n---\nSteps.\n",
    )
    .expect("skill");

    std::fs::write(
        up.join(".adm/model.adm"),
        r#"model home (Home) {
  summary Shared assets
}

entity Email (메일) {
  summary One email
  identity One email
  repository external {
    id Message ID
    op get (메일 읽기) {
      skill .adm/skills/fetch-mail
    }
    op up-where (상류 위치) {
      run sh .adm/scripts/where.sh
    }
  }
  method up-ping (상류 핑) {
    run sh .adm/scripts/where.sh
  }
}

service up-svc (상류 서비스) {
  run sh .adm/scripts/where.sh
  description 상류에서 실행되는 서비스다.
}
"#,
    )
    .expect("up model");

    std::fs::write(
        app.join(".adm/model.adm"),
        r#"model app (앱) {
  summary Main app
  upstream home ../home
}

use home.Email {
  method local-archive (로컬 보관) {
    run sh .adm/scripts/where.sh
    description 로컬 모델 루트에서 실행한다.
  }
}

use home.up-svc

entity TaskItem (항목) {
  summary 항목 하나
  identity 항목 하나
  repository yaml {
    op find-hard (복잡 조회) {
      skill .adm/skills/search-mail
    }
    op quick-count (빠른 집계) {
      run sh .adm/scripts/where.sh
    }
  }
  method sync (동기화) {
    run sh .adm/scripts/where.sh
    description 로컬 루트에서 동기화한다.
  }
}

service run-svc (실행 서비스) {
  run sh .adm/scripts/where.sh
  description """
    첫 줄 요약이다.
    둘째 줄 상세다.
    """
}

service prose-svc (글 서비스) {
  description """
    글 서비스 첫 줄.
    글 서비스 둘째 줄.
    """
}
"#,
    )
    .expect("app model");

    let ctx = Context::new(app.clone(), Anchor::Explicit, None).with_path(Some("/usr/bin:/bin".into()));
    let ck = check::run(&ctx, &Default::default()).expect("check");
    assert!(!ck.failed(), "unexpected check errors: {:?}", ck.diagnostics);

    // 1. `adm brief` folds multi-line service descriptions to one line + `adm model <name>`.
    let br = brief::run(&ctx).expect("brief");
    let br_text = adm_core::render::brief(&br);
    assert!(br_text.contains("→ run · adm run home.up-svc · 상류에서 실행되는 서비스다. · from upstream home"), "{br_text}");
    assert!(br_text.contains("→ run · adm run run-svc · 첫 줄 요약이다.… · adm model run-svc"), "{br_text}");
    assert!(br_text.contains("→ 글 서비스 첫 줄.… · adm model prose-svc"), "{br_text}");

    // 2. `adm model` renders `run` methods, `skill` ops, and `run`/`prose` services.
    let mv = modelview::run(&ctx, Some("TaskItem")).expect("model TaskItem");
    let mv_text = adm_core::render::model(&mv);
    assert!(mv_text.contains("- sync → adm run TaskItem.sync [args…] · runs in the model root"), "{mv_text}");
    assert!(mv_text.contains("- find-hard → .adm/skills/search-mail/SKILL.md\n  Search emails with complex filters."), "{mv_text}");
    assert!(mv_text.contains("- quick-count → adm run TaskItem.quick-count [args…] · runs in the model root"), "{mv_text}");

    let mv_email = modelview::run(&ctx, Some("home.Email")).expect("model home.Email");
    let mv_email_text = adm_core::render::model(&mv_email);
    assert!(mv_email_text.contains("- up-ping → adm run home.Email.up-ping [args…] · runs in upstream root ../home"), "{mv_email_text}");
    assert!(
        mv_email_text.contains("- local-archive → adm run home.Email.local-archive [args…] · runs in the model root"),
        "{mv_email_text}"
    );
    assert!(mv_email_text.contains("- get → adm read home.Email/<id> (skill: ../home/.adm/skills/fetch-mail/SKILL.md)"), "{mv_email_text}");

    let mv_svc = modelview::run(&ctx, Some("run-svc")).expect("model run-svc");
    let mv_svc_text = adm_core::render::model(&mv_svc);
    assert!(mv_svc_text.contains("→ adm run run-svc [args…] · runs in the model root"), "{mv_svc_text}");

    // 3. `adm run` executes ops, methods, services, upstream activities, and locally-added `use` methods in the right root.
    assert_eq!(run::run(&ctx, "TaskItem.sync", &[], true).expect("sync").stdout, "app|app");
    assert_eq!(run::run(&ctx, "TaskItem.quick-count", &[], true).expect("op").stdout, "app|app");
    assert_eq!(run::run(&ctx, "run-svc", &[], true).expect("svc").stdout, "app|app");
    assert_eq!(run::run(&ctx, "home.up-svc", &[], true).expect("up-svc").stdout, "home|home");
    assert_eq!(run::run(&ctx, "home.Email.up-where", &[], true).expect("up-op").stdout, "home|home");
    assert_eq!(run::run(&ctx, "home.Email.up-ping", &[], true).expect("up-method").stdout, "home|home");
    assert_eq!(run::run(&ctx, "home.Email.local-archive", &[], true).expect("added-method").stdout, "app|app");

    // 4. Non-run activities return `agent-activity` with guidance.
    let err_prose = run::run(&ctx, "prose-svc", &[], true).expect_err("prose");
    assert_eq!(err_prose.code, "agent-activity");
    let err_skill = run::run(&ctx, "TaskItem.find-hard", &[], true).expect_err("skill");
    assert_eq!(err_skill.code, "agent-activity");
    assert!(err_skill.message.contains(".adm/skills/search-mail/SKILL.md"));

    // 5. `adm read` on a `skill` `op get` returns `agent-activity` with its SKILL.md path.
    let rd = read::run(
        &ctx,
        &read::ReadArgs { address: "home.Email/m-1".into(), inside: None, depth: read::Depth::N(1), offset: 0, limit: None, all: false },
    )
    .expect_err("skill get");
    assert_eq!(rd.code, "agent-activity");
    assert!(rd.message.contains("fetch-mail/SKILL.md"), "{}", rd.message);

    // 6. `adm impact <Entity>.<op>` works symmetrically with methods.
    let imp = impact::run(&ctx, "TaskItem.find-hard", false).expect("impact op");
    assert_eq!(imp.kind, impact::ImpactKind::Op);
    assert_eq!(imp.title, "복잡 조회");
}

#[test]
fn op_and_method_share_entity_namespace_and_use_blocks_cannot_collide_with_ops() {
    let s = common::Scratch::new("op-method-collision");
    let up = s.path().join("home");
    let app = s.path().join("app");
    std::fs::create_dir_all(up.join(".adm")).expect("dir");
    std::fs::create_dir_all(app.join(".adm")).expect("dir");

    std::fs::write(
        up.join(".adm/model.adm"),
        r#"model home (Home) {
  summary Home
}
entity Email (메일) {
  summary 메일
  identity 메일
  repository external {
    id id
    op get (읽기) {
      description 읽기
    }
    op list (목록) {
      description 목록
    }
  }
}
"#,
    )
    .expect("up");

    std::fs::write(
        app.join(".adm/model.adm"),
        r#"model app (앱) {
  summary App
  upstream home ../home
}
use home.Email {
  method list (겹치는 메서드) {
    description 상류 op와 이름이 겹친다
  }
}
entity Item (항목) {
  summary 항목
  identity 항목
  repository yaml {
    op check (조회) {
      description 조회
    }
  }
  method check (검증) {
    description 검증
  }
}
"#,
    )
    .expect("app");

    let ctx = Context::new(app, Anchor::Explicit, None);
    let ck = check::run(&ctx, &Default::default()).expect("check");
    assert!(ck.diagnostics.iter().any(|d| d.code == "name-duplicate" && d.message.contains("`check`")), "{:?}", ck.diagnostics);
    assert!(ck.diagnostics.iter().any(|d| d.code == "use-block-invalid" && d.message.contains("`list`")), "{:?}", ck.diagnostics);
}
