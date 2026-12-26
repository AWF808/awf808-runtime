//! Give every harness the same fields and enumerations that Core accepts. The few
//! differences here describe work the Runtime does on behalf of a model.

use serde_json::{Value, json};
use std::sync::LazyLock;

const TOOLS: &[(&str, &str, &str)] = &[
    ("get_tasks", "", "Read the permitted board. Optional seat, state and page filters."),
    ("get_task", "", "Read the named occurrence, history, inputs and outstanding decisions."),
    (
        "claim_task",
        "ClaimTask",
        "Claim a ready occurrence at the observed revision. One attempt per session. The launch has already claimed your task.",
    ),
    ("create_task", "AgentCreateTask", "Record genuinely new work on this team. Reuse the same intent when referring to the same work."),
    (
        "update_task",
        "UpdateTask",
        "Record progress, a handoff, blocker, release or outcome. Only progress leaves the attempt open. Give one check per criterion, with evidence version IDs.",
    ),
    (
        "request_decision",
        "RequestDecision",
        "Ask the current supervisor. This ends the attempt unless blocks is false. A factual answer never approves a send.",
    ),
    ("file_tool_request", "ToolRequest", "Ask the Steward to review a missing capability. This grants nothing."),
    ("file_skill_publish_request", "SkillPublishRequest", "Propose a private procedure version for review. This publishes nothing."),
    (
        "save_checkpoint",
        "SaveCheckpoint",
        "Save private progress for your next session. Give relative workspace paths under files. Cite every source in evidence.",
    ),
    ("read_artifact", "", "Read an exact version. Supply a relative path to place a copy in the workspace. Without a path, returns UTF-8 text."),
    (
        "publish_artifact",
        "PublishArtifact",
        "Save an immutable version. Give a relative path or text content. Name source version IDs. Share only with intended seats.",
    ),
    ("record_choice", "RecordChoice", "Explain one consequential routine choice and name its evidence."),
    ("save_memory", "SaveMemory", "Keep a fact or procedure with its source versions."),
    ("save_private_skill", "SavePrivateSkill", "Save a private skill version. No execution right is granted."),
    ("save_coach_report", "CoachReport", "Give private guidance on the assigned feedback item."),
    ("use_tool", "UseTool", "Read a permitted operation at a named resource through the assigned connection."),
    (
        "dispatch_action",
        "DispatchAction",
        "Request one external action from the approved material. Core checks current authority. Never resend an uncertain effect.",
    ),
    ("list_unresolved_actions", "", "Read the effects awaiting independent evidence as the observer."),
    ("observe_action", "", "Check the receiver's independent record for the action on your reconciliation task. Never sends."),
    #[cfg(not(windows))]
    (
        "run_command",
        "",
        "Run a shell command in this attempt's isolated workspace. No network, credentials or persistent files. Results include code, stdout and stderr.",
    ),
];

/// The generated schemas refer to each other. Each dynamic tool instead
/// receives one self-contained schema.
fn expand(value: &Value, schemas: &Value) -> Value {
    // The contract permits arbitrary JSON for structured facts and outcomes.
    // Provider tool schemas require each property to declare a concrete type.
    if value.as_object().is_some_and(|object| object.is_empty()) {
        return json!({"type":"object","additionalProperties":true});
    }
    if let Some(reference) = value["$ref"].as_str() {
        let name = reference.rsplit('/').next().expect("a schema name");
        return expand(&schemas[name], schemas);
    }
    // Schema keywords have meaning only on a schema. Removing them from
    // the properties map would also remove the required task field "title".
    let mut schema = value.clone();
    if let Some(object) = schema.as_object_mut() {
        for keyword in ["format", "default", "title"] {
            object.remove(keyword);
        }
        if let Some(properties) = object.get_mut("properties").and_then(Value::as_object_mut) {
            for field in properties.values_mut() {
                *field = expand(field, schemas);
            }
        }
        for keyword in ["items", "additionalProperties"] {
            if let Some(child) = object.get_mut(keyword).filter(|child| child.is_object()) {
                *child = expand(child, schemas);
            }
        }
    }
    schema
}

fn input(name: &str, schema: &str, schemas: &Value) -> Value {
    let mut body =
        if schema.is_empty() { json!({"type":"object","properties":{}, "additionalProperties":false}) } else { expand(&schemas[schema], schemas) };
    for key in ["claim", "execution", "digest", "failure", "model", "usage", "expected_revision"] {
        if key == "expected_revision" && name == "claim_task" {
            continue;
        }
        body["properties"].as_object_mut().expect("tool fields").remove(key);
        if let Some(required) = body.get_mut("required").and_then(Value::as_array_mut) {
            required.retain(|field| field != key);
        }
    }
    let mut add = |key: &str, field: Value, required: bool| {
        body["properties"][key] = field;
        if required {
            if body.get("required").is_none() {
                body["required"] = json!([]);
            }
            body["required"].as_array_mut().expect("required fields").push(json!(key));
        }
    };
    let text = json!({"type":"string"});
    match name {
        "get_tasks" => {
            add("seat_id", text.clone(), false);
            add("cursor", text, false);
            add("state", expand(&schemas["OccurrenceState"], schemas), false);
            add("limit", json!({"type":"integer"}), false);
        }
        "get_task" => add("occurrence_id", text, true),
        "observe_action" => add("action_id", text, true),
        "publish_artifact" => {
            add("path", text.clone(), false);
            add("content", text, false);
        }
        "read_artifact" => {
            add("version_id", text.clone(), true);
            add("path", text, false);
        }
        "use_tool" => add("query", json!({"type":"object","additionalProperties":text}), false),
        "save_checkpoint" => add("files", json!({"type":"array","items":text}), true),
        "run_command" => add("script", text, true),
        _ => {}
    }
    body
}

pub(super) static DEFINITIONS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    let schemas: Value = serde_json::from_str(include_str!("../client/tools.json")).expect("the generated schemas");
    TOOLS.iter().map(|(name, schema, description)| {
        json!({"type":"function", "name":name, "description":description, "inputSchema":input(name, schema, &schemas)})
    }).collect()
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_parameter_names_a_type() {
        fn check(value: &Value) {
            assert!(value["type"].is_string(), "Untyped parameter {value}");
            if let Some(required) = value["required"].as_array() {
                for name in required {
                    assert!(value["properties"].get(name.as_str().unwrap()).is_some(), "Missing required property {name} in {value}");
                }
            }
            if let Some(properties) = value["properties"].as_object() {
                for field in properties.values() {
                    check(field);
                }
            }
            if let Some(items) = value.get("items") {
                check(items);
            }
        }
        for tool in DEFINITIONS.iter() {
            check(&tool["inputSchema"]);
        }
    }

    #[test]
    fn the_model_cannot_supply_credentials_or_claim_bindings() {
        for tool in DEFINITIONS.iter() {
            let schema = &tool["inputSchema"];
            assert_eq!(schema["type"], "object", "{tool}");
            assert!(!schema.to_string().contains("$ref"));
            for key in ["claim", "credential", "secret_name", "execution", "usage", "model", "digest"] {
                assert!(schema["properties"].get(key).is_none(), "{tool}");
            }
        }
    }
}
