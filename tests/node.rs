#![cfg(unix)]

//! A node against a loopback service and a stand-in for Codex.
//! No external account, model call or live service.

use awf_runtime::client::types::{ConnectNode, HarnessKind, PollNode};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use serde_json::{Value, json};
use std::{
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Output, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{process::Command, time::timeout};

const CREDENTIAL: &str = "synthetic-node";
const ID: &str = "00000000-0000-7000-8000-000000000001";
const PLACE: &str = "00000000-0000-7000-8000-000000000002";

/// Answer preflight requests and ask the Runtime to create and publish one file.
const CODEX: &str = r#"#!/usr/bin/env python3
import json, os, sys

def tool(number, operation, **arguments):
    params = dict(threadId="thread", turnId="turn", callId=str(number), tool=operation, arguments=arguments)
    print(json.dumps(dict(id=number, method="item/tool/call", params=params)), flush=True)
    reply = json.loads(sys.stdin.readline())
    assert reply["id"] == number and reply["result"]["success"]
    return json.loads(reply["result"]["contentItems"][0]["text"])

if sys.argv[1:] == ["--version"]:
    print("codex-cli 0.179.0")
elif sys.argv[1:] in (["login"], ["login", "--device-auth"]):
    open(os.path.join(os.environ["CODEX_HOME"], "auth.json"), "w").close()
elif sys.argv[1:] == ["login", "status"]:
    sys.exit(0 if os.path.exists(os.path.join(os.environ["CODEX_HOME"], "auth.json")) else 1)
else:
    assert not any(name.startswith("AWF") for name in os.environ)
    for line in sys.stdin:
        message = json.loads(line)
        method, params = message["method"], message.get("params", {})
        if "id" not in message:
            continue
        result = {
            "initialize": lambda: {},
            "account/read": lambda: {"account": {"type": "chatgpt", "email": "ada@example.test"}},
            "model/list": lambda: {"data": [{"model": "fixture", "isDefault": True, "supportedReasoningEfforts": []}]},
            "thread/start": lambda: {
                "thread": {"id": "thread"}, "model": params["model"], "modelProvider": "openai", "isolatedDynamicTools": True,
                "sandbox": {"type": "readOnly", "networkAccess": False}, "approvalPolicy": "never", "instructionSources": []},
            "turn/start": lambda: {"turn": {"id": "turn"}},
        }[method]()
        print(json.dumps({"id": message["id"], "result": result}), flush=True)
        if method == "turn/start":
            prompt = params["input"][0]["text"]
            assert "synthetic-session" not in prompt and "synthetic-node" not in prompt
            assert json.loads(prompt)["occurrence"]["summary"]["state"] == "in_progress"
            assert tool(21, "run_command", script="printf verified > proof.txt")["code"] == 0
            proof = tool(22, "publish_artifact", name="proof.txt", path="proof.txt", purpose="Check", media_type="text/plain")
            tool(23, "update_task", change="done", outcome={"summary": "File written"}, evidence=[proof["id"]])
"#;

#[derive(Default)]
struct Cloud {
    worker: Option<&'static str>,
    offer: bool,
    late_offer: bool,
    in_flight: bool,
    hold_upload: bool,
    stale: bool,
    recovered: usize,
    requests: usize,
    expired: bool,
    redeemed: usize,
    failures: usize,
    revoked: bool,
    connected: Vec<ConnectNode>,
    polls: Vec<PollNode>,
    work: work::Record,
}

type Shared = Arc<Mutex<Cloud>>;

fn refused(status: StatusCode, reason: &str) -> Response {
    let body = json!({"type": "about:blank", "title": "Refused", "status": status.as_u16(), "reason": reason,
                      "detail": "Synthetic refusal", "retry": "never"});
    (status, [("content-type", "application/problem+json")], body.to_string()).into_response()
}

fn known(cloud: &Cloud, headers: &HeaderMap) -> bool {
    !cloud.revoked && headers.get("authorization").is_some_and(|v| v.as_bytes() == format!("Bearer {CREDENTIAL}").as_bytes())
}

async fn ask(State(cloud): State<Shared>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    assert!(headers.get("authorization").is_none(), "nothing vouches for a computer before its approval");
    assert_eq!((&body["workspace_id"], &body["node_name"]), (&json!(PLACE), &json!("laptop")));
    cloud.lock().unwrap().requests += 1;
    let minutes = if cloud.lock().unwrap().expired { -1 } else { 10 };
    let expires = chrono::Utc::now() + chrono::Duration::minutes(minutes);
    let asked = json!({"id": ID, "code": "BCDF-GHJK", "poll_token": "synthetic-poll", "expires_at": expires});
    (StatusCode::CREATED, Json(asked)).into_response()
}

async fn redeem(State(cloud): State<Shared>, Json(body): Json<Value>) -> Response {
    assert_eq!(body["poll_token"], "synthetic-poll");
    let mut cloud = cloud.lock().unwrap();
    cloud.redeemed += 1;
    match cloud.redeemed {
        1 => Json(json!({"status": "pending"})).into_response(),
        // The service restarts while a person reads the code.
        2 => StatusCode::BAD_GATEWAY.into_response(),
        _ => Json(json!({"status": "redeemed", "node_id": ID, "credential": CREDENTIAL})).into_response(),
    }
}

async fn connect(State(cloud): State<Shared>, headers: HeaderMap, Json(body): Json<ConnectNode>) -> Response {
    let mut cloud = cloud.lock().unwrap();
    if !known(&cloud, &headers) {
        return refused(StatusCode::UNAUTHORIZED, "unauthenticated");
    }
    cloud.connected.push(body);
    let node = json!({"id": ID, "workspace_id": PLACE, "name": "laptop", "machine": "laptop", "status": "active", "online": true,
                      "all_teams": true, "team_ids": [], "capacity": 2, "active_sessions": u8::from(cloud.stale), "revision": 1});
    Json(node).into_response()
}

async fn poll(State(cloud): State<Shared>, headers: HeaderMap, Json(body): Json<PollNode>) -> Response {
    {
        let mut cloud = cloud.lock().unwrap();
        if !known(&cloud, &headers) {
            return refused(StatusCode::UNAUTHORIZED, "unauthenticated");
        }
        if cloud.stale {
            assert_eq!((body.free, body.wait, body.running.len()), (0, Some(0), 0));
            cloud.stale = false;
            cloud.recovered += 1;
            cloud.work.claimed = false;
            return Json(json!({"launches": [], "stop": []})).into_response();
        }
        if body.free > 0 && (body.wait == Some(0) || std::mem::take(&mut cloud.offer)) {
            return Json(json!({"launches": [work::launch(cloud.worker)], "stop": []})).into_response();
        }
        cloud.polls.push(body);
        if cloud.late_offer {
            cloud.in_flight = true;
        } else if cloud.polls.len() == 1 {
            cloud.failures += 1;
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    }
    while cloud.lock().unwrap().late_offer {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    if std::mem::take(&mut cloud.lock().unwrap().in_flight) {
        return Json(json!({"launches": [work::launch(cloud.lock().unwrap().worker)], "stop": []})).into_response();
    }
    tokio::time::sleep(Duration::from_millis(50)).await;
    Json(json!({"launches": [], "stop": []})).into_response()
}

struct Computer {
    cloud: Shared,
    address: String,
    home: PathBuf,
}

impl Computer {
    async fn new() -> Computer {
        let cloud = Shared::default();
        let routes = Router::new()
            .route("/runtime/v1/pairing-requests", post(ask))
            .route("/runtime/v1/pairing-requests/{id}/redeem", post(redeem))
            .route(
                "/runtime/v1/meta",
                axum::routing::get(|headers: HeaderMap| async move {
                    assert!(headers.get("authorization").is_none());
                    assert_eq!(headers["api-version"], "1.0");
                    Json(json!({"interface_version": "1.0"}))
                }),
            )
            .route("/runtime/v1/node/connect", post(connect))
            .route("/runtime/v1/node/poll", post(poll))
            .merge(work::routes())
            .with_state(cloud.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}/runtime", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, routes).await });
        let home = std::env::temp_dir().join(format!("awf-runtime-test-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::set_permissions(&home, PermissionsExt::from_mode(0o700)).unwrap();
        std::fs::write(home.join("codex-program"), CODEX).unwrap();
        std::fs::set_permissions(home.join("codex-program"), PermissionsExt::from_mode(0o700)).unwrap();
        Computer { cloud, address, home }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_awf-runtime"));
        command
            .kill_on_drop(true)
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap())
            // The service manager of the real user is never touched.
            .env("HOME", &self.home)
            .env("AWF_RUNTIME_HOME", self.home.join("node"))
            .env("AWF_CODEX_PROGRAM", self.home.join("codex-program"))
            .args(args);
        command
    }

    async fn run(&self, args: &[&str]) -> Output {
        timeout(Duration::from_secs(60), self.command(args).output()).await.expect("Runtime timed out").unwrap()
    }

    async fn pair(&self) -> Output {
        self.run(&["pair", "--core", &self.address, "--workspace", PLACE, "--name", "laptop"]).await
    }
}

impl Drop for Computer {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_computer_joins_once_and_keeps_its_credential_to_itself() {
    let it = Computer::new().await;
    let done = it.pair().await;
    let shown = text(&done.stdout);
    assert!(done.status.success(), "{}", text(&done.stderr));
    assert!(shown.contains("BCDF-GHJK") && shown.contains("Machine") && shown.contains("Paired laptop"), "{shown}");
    assert!(!shown.contains(CREDENTIAL) && !shown.contains("synthetic-poll"), "a secret is never shown");
    let file = it.home.join("node/registration.json");
    assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    let registration = std::fs::read_to_string(&file).unwrap();
    assert!(registration.contains(CREDENTIAL));
    let again = it.pair().await;
    assert!(!again.status.success() && text(&again.stderr).contains("--replace"), "{}", text(&again.stderr));

    // A stale response must neither display a code nor replace a working registration.
    it.cloud.lock().unwrap().expired = true;
    let expired = it.run(&["pair", "--replace", "--core", &it.address, "--workspace", PLACE, "--name", "laptop"]).await;
    assert!(!expired.status.success() && text(&expired.stderr).contains("expired"), "{}", text(&expired.stderr));
    assert!(!text(&expired.stdout).contains("BCDF-GHJK"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), registration);
    assert_eq!(it.cloud.lock().unwrap().redeemed, 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn up_resumes_the_same_request_then_reuses_a_running_node() {
    let it = Computer::new().await;
    let mut first = it
        .command(&["up", "--workspace", PLACE, "--core", &it.address, "--name", "laptop", "--device-auth", "--foreground"])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let pending = it.home.join("node/pairing.json");
    let until = Instant::now() + Duration::from_secs(30);
    while it.cloud.lock().unwrap().redeemed == 0 {
        assert!(first.try_wait().unwrap().is_none() && Instant::now() < until, "the node never requested approval");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    first.kill().await.unwrap();
    assert_eq!(std::fs::metadata(&pending).unwrap().permissions().mode() & 0o777, 0o600);
    let mut resumed = it.command(&["up", "--foreground"]).stdout(Stdio::piped()).spawn().unwrap();
    let until = Instant::now() + Duration::from_secs(30);
    while it.cloud.lock().unwrap().polls.is_empty() {
        assert!(resumed.try_wait().unwrap().is_none() && Instant::now() < until, "the node never started");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(!pending.exists());
    let again = it.run(&["up"]).await;
    assert!(again.status.success() && text(&again.stdout).contains("already in use"));
    assert!(!it.run(&["up", "--workspace", ID]).await.status.success());
    assert_eq!(it.cloud.lock().unwrap().requests, 1);
    it.cloud.lock().unwrap().revoked = true;
    let output = timeout(Duration::from_secs(30), resumed.wait_with_output()).await.unwrap().unwrap();
    let shown = text(&output.stdout);
    assert!(shown.contains("BCDF-GHJK") && shown.contains("Paired laptop"));
    assert!(!shown.contains("synthetic-poll") && !shown.contains(CREDENTIAL));
}

#[tokio::test]
async fn login_checks_the_codex_on_path_before_starting_sign_in() {
    let it = Computer::new().await;
    let bin = it.home.join("local bin");
    std::fs::create_dir(&bin).unwrap();
    let codex = bin.join("codex");
    std::fs::rename(it.home.join("codex-program"), &codex).unwrap();
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let login = || {
        let mut command = it.command(&["login"]);
        command.env_remove("AWF_CODEX_PROGRAM").env("PATH", &path);
        command
    };
    std::fs::write(&codex, CODEX.replace("0.179.0", "0.178.9")).unwrap();
    let old = login().output().await.unwrap();
    assert!(!old.status.success() && text(&old.stderr).contains("Codex 0.179 or later"), "{}", text(&old.stderr));
    assert!(!it.home.join("node/codex/auth.json").exists());
    std::fs::write(&codex, CODEX).unwrap();
    let current = login().output().await.unwrap();
    assert!(current.status.success(), "{}", text(&current.stderr));
}

#[tokio::test]
async fn isolation_and_git_work_before_pairing() {
    let it = Computer::new().await;
    let checked = it.run(&["check"]).await;
    assert!(checked.status.success(), "{} {}", text(&checked.stdout), text(&checked.stderr));
    let report: Value = serde_json::from_slice(&checked.stdout).unwrap();
    assert_eq!(report["enforced"], true, "{report}");
    assert!(report["checks"].as_array().unwrap().iter().any(|check| check["name"] == "git" && check["passed"] == true), "{report}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_node_offers_what_it_has_and_stops_when_it_is_withdrawn() {
    let it = Computer::new().await;
    assert!(it.pair().await.status.success());
    let before = text(&it.run(&["status"]).await.stdout);
    assert!(before.contains("awf-runtime login") && before.contains("Service    not installed"), "{before}");
    let login = it.run(&["login"]).await;
    assert!(login.status.success(), "{}", text(&login.stderr));
    let after = text(&it.run(&["status"]).await.stdout);
    assert!(after.contains("Codex      ready"), "{after}");
    assert!(after.contains("Isolation  ready"), "this test needs a working isolation, see the README: {after}");

    let mut node = it.command(&["run", "--service"]).stderr(Stdio::null()).spawn().unwrap();
    let until = Instant::now() + Duration::from_secs(30);
    // One answer was lost on the way, and the node connected again by itself.
    while it.cloud.lock().unwrap().polls.len() < 4 {
        assert!(Instant::now() < until, "the node does not poll");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    {
        let mut cloud = it.cloud.lock().unwrap();
        assert!(cloud.failures == 1 && cloud.connected.len() == 2);
        let offered = &cloud.connected[1].capabilities;
        assert!(offered.isolation.enforced);
        assert_eq!(offered.harnesses.len(), 1, "an unconfigured distribution offers Codex only");
        assert!(offered.harnesses[0].harness == HarnessKind::Codex && offered.harnesses[0].ready);
        assert_eq!(offered.harnesses[0].models[0].model, "fixture");
        assert_eq!(cloud.polls[1].free, 2);
        cloud.revoked = true;
    }
    let ended = timeout(Duration::from_secs(30), node.wait()).await.expect("node did not stop after withdrawal").unwrap();
    assert!(ended.success(), "a withdrawn node does not start again");
    let direct = it.run(&["run"]).await;
    assert!(!direct.status.success() && text(&direct.stderr).contains("Pair this computer again"), "{}", text(&direct.stderr));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_credential_only_travels_over_a_safe_address() {
    let it = Computer::new().await;
    let refused = it.run(&["pair", "--core", "http://app.example.test/runtime", "--workspace", PLACE, "--name", "laptop"]).await;
    assert!(!refused.status.success() && text(&refused.stderr).contains("HTTPS"), "{}", text(&refused.stderr));
}

/// What a single poll receives and what the service observes independently
/// of the Runtime's exit code.
mod work {
    use super::*;
    use awf_runtime::client::digest;
    use axum::{
        extract::Request,
        middleware::{Next, from_fn},
        routing::get,
    };
    use chrono::Utc;
    use uuid::Uuid;

    const TEAM: Uuid = Uuid::from_u128(3);
    const SEAT: Uuid = Uuid::from_u128(4);
    const AGENT: Uuid = Uuid::from_u128(5);
    const SESSION: Uuid = Uuid::from_u128(6);
    const TASK: Uuid = Uuid::from_u128(7);
    const ITEM: Uuid = Uuid::from_u128(8);
    const ATTEMPT: Uuid = Uuid::from_u128(9);
    const VERSION: Uuid = Uuid::from_u128(10);
    const CREATED: &str = "2026-01-01T00:00:00Z";

    #[derive(Default)]
    pub(super) struct Record {
        pub(super) claimed: bool,
        blob: String,
        published: bool,
        update: Value,
        ended: Value,
    }

    const MODEL: &str = "openai/gpt-fixture";

    pub(super) fn launch(worker: Option<&str>) -> Value {
        json!({"session_id": SESSION, "credential": "synthetic-session", "agent_id": AGENT, "agent_name": "Ada",
               "team_id": TEAM, "team_name": "Reports", "seat_id": SEAT, "seat_name": "Writer", "trigger": "ready",
               "harness": worker.unwrap_or("codex"), "model": if worker.is_some(){MODEL}else{"fixture"}, "expires_at": Utc::now() + chrono::Duration::minutes(5)})
    }

    fn summary(claimed: bool) -> Value {
        json!({"id": ITEM, "task_id": TASK, "team_id": TEAM, "seat_id": SEAT, "title": "Write proof", "kind": "file",
               "held": false, "attempts": u8::from(claimed), "fields": {}, "blockers": [], "prerequisites": [],
               "due_at": CREATED, "updated_at": CREATED, "state": if claimed {"in_progress"} else {"ready"}, "revision": if claimed {2} else {1}})
    }

    async fn occurrence(State(cloud): State<Shared>) -> Json<Value> {
        let cloud = cloud.lock().unwrap();
        let claimed = cloud.work.claimed;
        let mut item = json!({
            "summary": summary(claimed), "created_at": CREATED, "created_late": false, "generation": u8::from(claimed),
            "actions": [], "artifacts": [], "attempts": [], "blockers": [], "choices": [], "decisions": [], "shared": [],
            "transitions": [], "verdicts": [],
            "task": {"id": TASK, "team_id": TEAM, "title": "Write proof", "kind": "file", "revision": 1, "inputs": [],
                     "fields": {}, "instructions": "Write proof.txt", "constraints": [], "evidence": [], "criteria": [],
                     "created_at": CREATED, "updated_at": CREATED, "created_by": {"kind": "user", "name": "Reader"}}
        });
        if claimed {
            item["current_attempt_id"] = json!(ATTEMPT);
            item["attempts"] = json!([{
                "id": ATTEMPT, "generation": 1, "number": 1, "node_id": ID, "session_id": SESSION, "assignment_id": Uuid::from_u128(11),
                "agent_id": AGENT, "agent_name": "Ada", "seat_id": SEAT, "seat_name": "Writer", "started_at": CREATED,
                "configuration": {}, "progress": {}, "inputs": [], "evidence": [], "harness": cloud.worker.unwrap_or("codex"), "task_revision": 1, "team_definition_revision": 1
            }]);
        }
        Json(item)
    }

    async fn context(State(cloud): State<Shared>) -> Json<Value> {
        let seat = json!({"id": SEAT, "team_id": TEAM, "name": "Writer", "role": "worker", "revision": 1, "max_parallel": 1,
                          "responsibility": "Write reports", "instructions": "", "wake": {"on_ready": true}});
        Json(json!({
            "session_id": SESSION, "workspace_id": PLACE, "seat": seat, "seats": [seat],
            "authority": [], "guidance": [], "memories": [], "skills": [],
            "agent": {"id": AGENT, "workspace_id": PLACE, "name": "Ada", "harness": cloud.lock().unwrap().worker.unwrap_or("codex"), "description": "", "status": "active",
                      "created_at": CREATED, "revision": 1, "seats": []},
            "team": {"id": TEAM, "workspace_id": PLACE, "name": "Reports", "kind": "blank", "status": "active", "goal": "Write",
                     "created_at": CREATED, "revision": 1, "definition_revision": 1, "fields": [], "rules": {}, "seats": [seat]}
        }))
    }

    fn claim() -> Value {
        json!({"attempt_id": ATTEMPT, "occurrence_id": ITEM, "generation": 1})
    }

    fn committed(subject: &str, id: Uuid, revision: u64, data: Value) -> Json<Value> {
        Json(json!({"data": data, "reference": {"id": id, "subject": subject, "revision": revision, "position": revision, "replayed": false}}))
    }

    async fn grant(State(cloud): State<Shared>, Json(body): Json<Value>) -> impl IntoResponse {
        assert_eq!(body["occurrence_id"], json!(ITEM));
        assert_eq!(body["expected_revision"], 1);
        let mut cloud = cloud.lock().unwrap();
        assert_eq!(body["execution"]["model"], if cloud.worker.is_some() { MODEL } else { "fixture" });
        if let Some(kind) = cloud.worker {
            assert_eq!(body["execution"]["provider"], kind);
            assert!(body["execution"]["harness_version"].is_string());
        }
        assert!(!cloud.work.claimed);
        cloud.work.claimed = true;
        let grant = json!({"live": true, "claim": claim(), "revision": 2, "lease_expires_at": Utc::now() + chrono::Duration::seconds(20)});
        (StatusCode::CREATED, committed("occurrence", ITEM, 2, grant))
    }

    async fn upload(State(cloud): State<Shared>, body: String) -> impl IntoResponse {
        let stored = json!({"digest": digest(body.as_bytes()), "size": body.len()});
        while cloud.lock().unwrap().hold_upload {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        cloud.lock().unwrap().work.blob = body;
        (StatusCode::CREATED, Json(stored))
    }

    async fn publish(State(cloud): State<Shared>, Json(body): Json<Value>) -> impl IntoResponse {
        let mut cloud = cloud.lock().unwrap();
        assert_eq!(body["digest"], digest(cloud.work.blob.as_bytes()));
        assert_eq!(body["claim"], claim());
        assert_eq!(body["name"], "proof.txt");
        cloud.work.published = true;
        let version = json!({"id": VERSION, "artifact_id": Uuid::from_u128(12), "team_id": TEAM, "attempt_id": ATTEMPT,
            "occurrence_id": ITEM, "accessible": true, "created_at": CREATED, "created_by": {"kind": "agent", "name": "Ada", "id": AGENT},
            "digest": body["digest"], "size": cloud.work.blob.len(), "version": 1, "name": body["name"], "media_type": body["media_type"],
            "purpose": body["purpose"], "shares": [], "sources": []});
        (StatusCode::CREATED, committed("artifact", VERSION, 1, version))
    }

    async fn update(State(cloud): State<Shared>, Json(body): Json<Value>) -> Json<Value> {
        let mut cloud = cloud.lock().unwrap();
        assert!(cloud.work.published && cloud.work.update.is_null());
        cloud.work.update = body;
        committed("occurrence", ITEM, 3, json!({"occurrence_id": ITEM, "revision": 3, "state": "done", "evidence_recorded": true}))
    }

    async fn end(State(cloud): State<Shared>, Json(body): Json<Value>) -> StatusCode {
        cloud.lock().unwrap().work.ended = body;
        StatusCode::NO_CONTENT
    }

    async fn session(request: Request, next: Next) -> Response {
        assert_eq!(request.headers()["authorization"], "Bearer synthetic-session");
        next.run(request).await
    }

    async fn models(headers: HeaderMap) -> Json<Value> {
        assert_eq!(headers["authorization"], "Bearer fixture-only");
        Json(json!({"data":[{"id":MODEL}]}))
    }

    async fn completion(headers: HeaderMap, Json(body): Json<Value>) -> Json<Value> {
        assert_eq!(headers["authorization"], "Bearer fixture-only");
        assert_eq!(body["model"], MODEL);
        assert_eq!(body["parallel_tool_calls"], false);
        assert_eq!(body["tools"].as_array().unwrap().len(), 20);
        let text = body["messages"][1]["content"].as_str().unwrap();
        assert!(!text.contains(CREDENTIAL) && !text.contains("synthetic-session"));
        let session: Value = serde_json::from_str(text).unwrap();
        let history = session["history"].as_array().unwrap();
        let (name, args) = match history.len() {
            0 => ("run_command", json!({"script":"printf verified > proof.txt"})),
            1 => {
                assert_eq!(history[0]["observation"]["result"]["code"], 0);
                ("publish_artifact", json!({"name":"proof.txt","path":"proof.txt","purpose":"Check","media_type":"text/plain"}))
            }
            2 => {
                ("update_task", json!({"change":"done","outcome":{"summary":"File written"},"evidence":[history[1]["observation"]["result"]["id"]]}))
            }
            _ => panic!("Turn after terminal transition"),
        };
        let call = json!({"id":"fixture","type":"function","function":{"name":name,"arguments":args.to_string()}});
        Json(json!({"model":MODEL,"choices":[{"finish_reason":"tool_calls","message":{"tool_calls":[call]}}],"usage":{"total_tokens":3}}))
    }

    pub(super) fn routes() -> Router<Shared> {
        Router::new()
            .route("/runtime/v1/agent/tasks", get(|| async { Json(json!({"complete": true, "items": [summary(false)]})) }))
            .route(&format!("/runtime/v1/agent/occurrences/{ITEM}"), get(occurrence))
            .route("/runtime/v1/agent/claims", post(grant))
            .route("/runtime/v1/agent/lease", post(|| async { Json(json!({"lease_expires_at":Utc::now()+chrono::Duration::seconds(20)})) }))
            .route("/runtime/v1/agent/board-checks", post(|| async { StatusCode::NO_CONTENT }))
            .route("/runtime/v1/agent/context", get(context))
            .route(
                &format!("/runtime/v1/agent/occurrences/{ITEM}/checkpoint"),
                get(|| async { Json(json!({"newer_actions": [], "newer_decisions": []})) }),
            )
            .route("/runtime/v1/blobs", post(upload))
            .route("/runtime/v1/agent/artifacts", post(publish))
            .route("/runtime/v1/agent/updates", post(update))
            .route("/runtime/v1/agent/end", post(end))
            .route_layer(from_fn(session))
            .route("/inference/models", get(models))
            .route("/inference/chat/completions", post(completion))
    }

    async fn until(it: &Computer, ready: impl Fn(&Cloud) -> bool) {
        timeout(Duration::from_secs(30), async {
            while !ready(&it.cloud.lock().unwrap()) {
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        })
        .await
        .expect("waiting for a worker transition");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn restart_reconciles_before_accepting_new_work() {
        let it = Computer::new().await;
        assert!(it.pair().await.status.success());
        assert!(it.run(&["login"]).await.status.success());
        it.cloud.lock().unwrap().hold_upload = true;
        it.cloud.lock().unwrap().offer = true;
        let mut worker = it.command(&["run", "--service"]).spawn().unwrap();
        until(&it, |c| c.work.claimed).await;
        worker.kill().await.unwrap();
        {
            let mut cloud = it.cloud.lock().unwrap();
            assert!(!cloud.work.published);
            cloud.stale = true;
            cloud.hold_upload = false;
        }
        let resumed = it.run(&["run", "--once"]).await;
        assert!(resumed.status.success(), "{}", text(&resumed.stderr));
        let cloud = it.cloud.lock().unwrap();
        assert_eq!((cloud.requests, cloud.recovered), (1, 1));
        assert!(cloud.work.published);
        assert_eq!(cloud.work.update["change"], "done");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_late_offer_is_reconciled_without_starting_work() {
        let it = Computer::new().await;
        it.cloud.lock().unwrap().late_offer = true;
        assert!(it.pair().await.status.success());
        assert!(it.run(&["login"]).await.status.success());
        let mut worker = it.command(&["run"]).spawn().unwrap();
        until(&it, |c| c.in_flight).await;
        assert!(it.run(&["down"]).await.status.success());
        it.cloud.lock().unwrap().late_offer = false;
        assert!(timeout(Duration::from_secs(30), worker.wait()).await.unwrap().unwrap().success());
        let cloud = it.cloud.lock().unwrap();
        assert!(!cloud.work.claimed);
        assert!(cloud.polls.last().is_some_and(|p| p.free == 0 && p.running.is_empty()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn down_drains_then_up_reuses_the_node_and_remove_requires_withdrawal() {
        let it = Computer::new().await;
        it.cloud.lock().unwrap().offer = true;
        it.cloud.lock().unwrap().hold_upload = true;
        assert!(it.pair().await.status.success());
        assert!(it.run(&["login"]).await.status.success());
        let mut worker = it.command(&["run"]).spawn().unwrap();
        until(&it, |c| c.work.claimed).await;
        let mut down = it.command(&["down", "--wait"]).spawn().unwrap();
        until(&it, |c| c.polls.last().is_some_and(|p| p.free == 0 && p.running == [SESSION])).await;
        assert!(down.try_wait().unwrap().is_none());
        let status: Value = serde_json::from_slice(&it.run(&["--json", "status"]).await.stdout).unwrap();
        assert_eq!(status["paused"], true);
        assert_eq!(status["active_sessions"], 1);
        let snapshot = it.run(&["activity"]).await;
        assert!(!text(&snapshot.stdout).contains(CREDENTIAL));
        let menu: Value = serde_json::from_slice(&snapshot.stdout).unwrap();
        assert_eq!(menu["tasks"], 1);
        assert_eq!(menu["paused"], true);
        assert_eq!(menu["connected"], true);
        assert_eq!(menu["node"], ID);
        it.cloud.lock().unwrap().hold_upload = false;
        assert!(timeout(Duration::from_secs(30), down.wait()).await.unwrap().unwrap().success());
        assert!(worker.wait().await.unwrap().success());
        assert!(it.cloud.lock().unwrap().work.published);
        let stopped: Value = serde_json::from_slice(&it.run(&["activity"]).await.stdout).unwrap();
        assert_eq!(stopped["tasks"], 0);
        assert_eq!(stopped["connected"], false);
        let polls = it.cloud.lock().unwrap().polls.len();
        assert!(it.run(&["run", "--service"]).await.status.success());
        assert_eq!(it.cloud.lock().unwrap().polls.len(), polls);
        let mut resumed = it.command(&["up", "--foreground"]).spawn().unwrap();
        until(&it, |c| c.polls.len() > polls && c.polls.last().unwrap().free == 2).await;
        assert_eq!(it.cloud.lock().unwrap().requests, 1);
        assert!(it.run(&["down", "--wait"]).await.status.success());
        assert!(resumed.wait().await.unwrap().success());
        assert!(!it.run(&["remove", "--confirm", ID]).await.status.success());
        it.cloud.lock().unwrap().revoked = true;
        assert!(!it.run(&["remove", "--confirm", PLACE]).await.status.success());
        assert!(it.run(&["remove", "--confirm", ID]).await.status.success());
        assert!(!it.home.join("node/registration.json").exists());
        assert!(!it.run(&["run", "--once"]).await.status.success());
    }

    #[tokio::test]
    async fn a_claimed_task_returns_a_file_and_cites_its_version() {
        let it = Computer::new().await;
        let paired = it.pair().await;
        assert!(paired.status.success(), "{}", text(&paired.stderr));
        let login = it.run(&["login"]).await;
        assert!(login.status.success(), "{}", text(&login.stderr));
        let done = it.run(&["run", "--once"]).await;
        assert!(done.status.success(), "{} {}", text(&done.stdout), text(&done.stderr));
        let cloud = it.cloud.lock().unwrap();
        let record = &cloud.work;
        assert!(record.claimed && record.published);
        assert_eq!(record.blob, "verified");
        assert_eq!(record.update["claim"], claim());
        assert_eq!(record.update["expected_revision"], 2);
        assert_eq!(record.update["change"], "done");
        assert_eq!(record.update["evidence"], json!([VERSION]));
        assert_eq!(record.ended["model"], "fixture");
        assert_eq!(record.ended["reason"], "Core accepted done");
    }

    // A Docker CLI stand-in checks the actual command, environment, stdin,
    // provider-specific envelope and each prior observation. It runs no image.
    const DOCKER: &str = r#"#!/usr/bin/env python3
import json, os, sys
args = sys.argv[1:]
assert not any(k.startswith("AWF_") for k in os.environ)
assert "fixture-only" not in " ".join(args)
if args[:2] == ["image","inspect"]:
    print("sha256:"+"a"*64)
    sys.exit()
assert args[0] == "run"
assert "--read-only" in args and "--cap-drop=ALL" in args and "--pull=never" in args
assert "--mount" not in args and "--volume" not in args and "--privileged" not in args
assert args[args.index("--network")+1] == "none"
i = args.index("--entrypoint")
client = args[i+1]
assert args[i+2] == "sha256:"+"a"*64
if args[-1] == "--version":
    assert "fixture-only" not in os.environ.values()
    print(client+" 1.2.3")
    sys.exit()
assert args[args.index("--model")+1] == "openai/gpt-fixture" if client != "python3" else args[-1] == "openai/gpt-fixture"
assert "fixture-only" in os.environ.values()
prompt = sys.stdin.read()
assert "synthetic-session" not in prompt and "synthetic-node" not in prompt and "fixture-only" not in prompt
if client == "agy":
    event = json.loads(prompt)
    assert event["event"] == "user"
    prompt = event["message"]["content"]
request = json.loads(prompt)
assert len(request["tools"]) == 20
session = request["session"]
kind = session["context"]["agent"]["harness"]
assert client == dict(claude_code="claude",opencode="opencode",antigravity="agy",github_copilot="copilot",
                      cursor="cursor-agent",pi="pi",hermes="python3",openclaw="openclaw")[kind]
history = session["history"]
if not history:
    op = dict(tool="run_command",arguments=dict(script="printf verified > proof.txt"))
elif len(history)==1:
    assert history[0]["observation"]["result"]["code"] == 0
    op = dict(tool="publish_artifact",arguments=dict(name="proof.txt",path="proof.txt",purpose="Check",media_type="text/plain"))
else:
    assert len(history)==2
    evidence = [history[1]["observation"]["result"]["id"]]
    op = dict(tool="update_task",arguments=dict(change="done",outcome=dict(summary="File written"),evidence=evidence))
text = json.dumps(op)
if client in ("claude","cursor-agent"):
    print(json.dumps(dict(type="result",is_error=False,result=text)))
elif client == "agy":
    print(json.dumps(dict(event="result",result=dict(status="SUCCESS",response=text))))
elif client == "opencode":
    print(json.dumps(dict(type="text",part=dict(text=text))))
elif client == "openclaw":
    print(json.dumps(dict(ok=True,status="ok",final=text,toolSummary=dict(calls=0))))
else:
    print(text)
"#;

    /// A registered computer with one configured harness.
    async fn configured(kind: &'static str, key_env: &str) -> Computer {
        let it = Computer::new().await;
        it.cloud.lock().unwrap().worker = Some(kind);
        let node = it.home.join("node");
        std::fs::create_dir(&node).unwrap();
        std::fs::set_permissions(&node, PermissionsExt::from_mode(0o700)).unwrap();
        let registration = json!({"core":it.address,"workspace_id":PLACE,"node_id":ID,"name":"laptop","credential":CREDENTIAL});
        let profile = if kind == "awf808_native" {
            json!({"harness":kind,"model":MODEL,"endpoint":it.address.replace("/runtime","/inference")})
        } else {
            json!({"harness":kind,"model":MODEL,"image":"fixture:1","network":"none","key_env":key_env})
        };
        for (name, content) in [
            (format!("{kind}.key"), "fixture-only".to_string()),
            ("registration.json".into(), registration.to_string()),
            ("harnesses.json".into(), json!([profile]).to_string()),
        ] {
            let path = node.join(name);
            std::fs::write(&path, content).unwrap();
            std::fs::set_permissions(&path, PermissionsExt::from_mode(0o600)).unwrap();
        }
        let docker = it.home.join("docker");
        std::fs::write(&docker, DOCKER).unwrap();
        std::fs::set_permissions(docker, PermissionsExt::from_mode(0o700)).unwrap();
        it
    }

    /// `up` and `doctor` from another terminal keep the choice of the service.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_service_without_codex_resumes_after_a_pause() {
        let it = configured("awf808_native", "").await;
        let units = it.home.join(".config/systemd/user");
        std::fs::create_dir_all(&units).unwrap();
        let home = it.home.join("node").canonicalize().unwrap();
        let unit = |more: &str| format!("Environment=\"AWF_RUNTIME_HOME={}\"\n{more}", home.display());
        std::fs::write(units.join("awf808-runtime.service"), unit("Environment=\"AWF_WITHOUT_CODEX=true\"\n")).unwrap();
        let manager = it.home.join("systemctl");
        let script =
            "#!/bin/sh\ncase \"$2\" in restart) touch \"$HOME/started\";; is-active) test -f \"$HOME/started\";; is-enabled) echo enabled;; esac\n";
        std::fs::write(&manager, script).unwrap();
        std::fs::set_permissions(&manager, PermissionsExt::from_mode(0o700)).unwrap();
        let run = |args: &[&str]| {
            let mut command = it.command(args);
            command.env("PATH", format!("{}:/usr/bin:/bin", it.home.display()));
            async move { timeout(Duration::from_secs(45), command.output()).await.unwrap().unwrap() }
        };
        assert!(run(&["down"]).await.status.success());
        let resumed = run(&["up"]).await;
        assert!(resumed.status.success(), "{} {}", text(&resumed.stdout), text(&resumed.stderr));
        assert!(text(&resumed.stdout).contains("awf808_native can receive"), "{}", text(&resumed.stdout));
        assert!(it.home.join("started").exists());
        let status: Value = serde_json::from_slice(&run(&["--json", "status"]).await.stdout).unwrap();
        assert_eq!((&status["paused"], &status["service"]), (&json!(false), &json!("running")));
        let report: Value = serde_json::from_slice(&run(&["--json", "doctor"]).await.stdout).unwrap();
        let names: Vec<_> = report["checks"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Service", "Workspace", "Isolation", "Harnesses"], "{report}");
        assert_eq!(report["ready"], true, "{report}");
        // A service that uses Codex never falls back to another harness.
        std::fs::write(units.join("awf808-runtime.service"), unit("")).unwrap();
        assert!(run(&["down"]).await.status.success());
        let refused = run(&["up"]).await;
        assert!(!refused.status.success() && text(&refused.stdout).contains("Codex can receive"), "{}", text(&refused.stdout));
        assert_eq!(it.cloud.lock().unwrap().requests, 0);
    }

    async fn worker(kind: &'static str, key_env: &str) {
        let it = configured(kind, key_env).await;
        let mut command = it.command(&["--without-codex", "run", "--once"]);
        command.env("PATH", format!("{}:/usr/bin:/bin", it.home.display()));
        let done = timeout(Duration::from_secs(45), command.output()).await.unwrap().unwrap();
        assert!(done.status.success(), "{} {}", text(&done.stdout), text(&done.stderr));
        assert!(!text(&done.stderr).contains("fixture-only"));
        let cloud = it.cloud.lock().unwrap();
        let offered = &cloud.connected[0].capabilities.harnesses;
        assert_eq!(offered.len(), 2);
        assert!(!offered[0].ready && offered[1].ready);
        assert_eq!(offered[1].harness.to_string(), kind);
        assert_eq!(offered[1].models[0].model, MODEL);
        let record = &cloud.work;
        assert!(record.claimed && record.published);
        assert_eq!(record.blob, "verified");
        assert_eq!(record.update["evidence"], json!([VERSION]));
        assert_eq!(record.ended["model"], MODEL);
        assert_eq!(record.ended["reason"], "Core accepted done");
        if kind == "awf808_native" {
            assert_eq!(record.ended["usage"]["total_tokens"], 9);
        }
    }

    macro_rules! cases {
        ($($kind:ident => $key:literal),+ $(,)?) => {
            $(#[tokio::test] async fn $kind() { worker(stringify!($kind), $key).await; })+
        }
    }

    cases! {
        awf808_native => "",
        claude_code => "ANTHROPIC_API_KEY",
        opencode => "OPENAI_API_KEY",
        antigravity => "GEMINI_API_KEY",
        github_copilot => "COPILOT_GITHUB_TOKEN",
        cursor => "CURSOR_API_KEY",
        pi => "OPENAI_API_KEY",
        hermes => "OPENAI_API_KEY",
        openclaw => "OPENAI_API_KEY",
    }
}

#[tokio::test]
async fn doctor_probes_without_reconnecting_and_logs_never_copy_private_details() {
    let it = Computer::new().await;
    assert!(it.pair().await.status.success());
    let check = it.run(&["--json", "doctor"]).await;
    let result: Value = serde_json::from_slice(&check.stdout).unwrap();
    assert!(!check.status.success());
    assert_eq!(result["ready"], false);
    assert_eq!(result["checks"][0]["ok"], false);
    assert_eq!(result["checks"][1]["ok"], true);
    assert_eq!(result["checks"][3]["ok"], false);
    assert!(it.cloud.lock().unwrap().connected.is_empty());
    assert!(!text(&check.stdout).contains(CREDENTIAL));
    let registration = it.home.join("node/registration.json");
    let mut saved: Value = serde_json::from_slice(&std::fs::read(&registration).unwrap()).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    saved["core"] = format!("http://{}/runtime", listener.local_addr().unwrap()).into();
    drop(listener);
    std::fs::write(&registration, serde_json::to_vec(&saved).unwrap()).unwrap();
    let unreachable = it.run(&["--json", "doctor"]).await;
    let result: Value = serde_json::from_slice(&unreachable.stdout).unwrap();
    assert!(!unreachable.status.success());
    assert_eq!(result["checks"][1]["ok"], false);
    assert!(result["checks"][1]["message"].as_str().unwrap().contains("unreachable"));
    assert!(!text(&unreachable.stdout).contains(CREDENTIAL));

    let dir = it.home.join("node/diagnostics");
    std::fs::write(
        dir.join("private.jsonl"),
        concat!(
            "{\"at\":\"2026-01-01T00:00:00Z\",\"event\":\"claimed\"}\n",
            "{\"at\":\"2026-01-01T00:00:02Z\",\"event\":\"tool_refused\",\"detail\":\"synthetic-node\"}\n",
            "{\"at\":\"2026-01-01T00:00:03Z\",\"event\":\"synthetic-node\"}\n",
            "{\"at\":\"synthetic-node\",\"event\":\"ending\"}\n",
            "{\"event\":\"interrupted\""
        ),
    )
    .unwrap();
    std::fs::write(dir.join("another.jsonl"), "{\"at\":\"2026-01-01T00:00:01Z\",\"event\":\"launched\"}\n").unwrap();
    let log = it.run(&["--json", "logs", "--limit", "2"]).await;
    assert!(log.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&log.stdout).unwrap(),
        json!([
            {"at":"2026-01-01T00:00:01Z","event":"launched"},
            {"at":"2026-01-01T00:00:02Z","event":"tool_refused"}
        ])
    );
    assert!(!text(&log.stderr).contains(CREDENTIAL));
    assert!(!it.run(&["logs", "--limit", "0"]).await.status.success());
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn doctor_reports_and_rechecks_a_stopped_user_service() {
    let it = Computer::new().await;
    assert!(it.pair().await.status.success());
    assert!(it.run(&["login"]).await.status.success());
    let manager = it.home.join("systemctl");
    let unit = it.home.join(".config/systemd/user");
    std::fs::create_dir_all(&unit).unwrap();
    std::fs::write(unit.join("awf808-runtime.service"), "").unwrap();
    std::fs::write(
        &manager,
        r#"#!/bin/sh
case "$*" in
  "--user is-active awf808-runtime.service") test -f "$HOME/started" ;;
  "--user restart awf808-runtime.service") touch "$HOME/started" ;;
  *) exit 2 ;;
esac
"#,
    )
    .unwrap();
    std::fs::set_permissions(&manager, PermissionsExt::from_mode(0o700)).unwrap();
    let search = format!("{}:{}", it.home.display(), std::env::var("PATH").unwrap());
    let diagnose = || {
        let mut c = it.command(&["--json", "doctor"]);
        c.env("PATH", &search);
        c
    };
    let stopped = diagnose().output().await.unwrap();
    assert!(!stopped.status.success());
    assert!(text(&stopped.stdout).contains("awf-runtime service restart"));
    assert!(it.command(&["service", "restart"]).env("PATH", &search).output().await.unwrap().status.success());
    let ready = diagnose().output().await.unwrap();
    assert!(ready.status.success(), "{}", text(&ready.stdout));
    assert_eq!(serde_json::from_slice::<Value>(&ready.stdout).unwrap()["ready"], true);
}
