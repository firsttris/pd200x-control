//! Sequences of commands with what they answer, which the frontend's mock backend runs too
//! (`app/src/lib/mock/shared-cases.test.ts`), so the two cannot drift apart.

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

use super::*;

const CASES: &str = include_str!("../../../../shared-cases/commands.json");

fn arg<T: DeserializeOwned>(args: &Value, name: &str) -> T {
    serde_json::from_value(args[name].clone()).unwrap_or_else(|e| panic!("{name} in {args}: {e}"))
}

fn text(args: &Value, name: &str) -> String {
    arg(args, name)
}

fn json<T: Serialize>(result: CmdResult<T>) -> CmdResult<Value> {
    result.map(|v| serde_json::to_value(v).unwrap())
}

/// What `commands.rs` does with a command.
fn run(hub: &Hub, cmd: &str, args: &Value) -> CmdResult<Value> {
    match cmd {
        "snapshot" => json(Ok(hub.snapshot())),
        "apply_change" => json(hub.apply(arg(args, "change"))),
        "apply_eq" => json(hub.apply_eq(&text(args, "id"))),
        "save_profile" => json(hub.save_profile(&text(args, "name"))),
        "import_profile" => json(hub.import_profile(&text(args, "text"), &text(args, "fallbackName"))),
        "rename_profile" => json(hub.rename_profile(&text(args, "id"), &text(args, "name"))),
        "delete_profile" => json(hub.delete_profile(&text(args, "id"))),
        "save_scene" => json(hub.save_scene(&text(args, "name"))),
        "apply_scene" => json(hub.apply_scene(&text(args, "id"))),
        "delete_scene" => json(hub.delete_scene(&text(args, "id"))),
        "set_boost" => json(hub.set_boost(arg(args, "db"))),
        "set_source_muted" => json(hub.set_source_muted(arg(args, "muted"))),
        "apply_calibration" => json(hub.apply_calibration(arg(args, "gain"), arg(args, "boostDb"))),
        "set_restore_on_connect" => json(hub.set_restore_on_connect(arg(args, "on"))),
        "start_recording" => json(hub.start_recording(arg(args, "slot"))),
        "stop_recording" => json(hub.stop_recording()),
        "play_recording" => json(hub.play_recording(arg(args, "slot"))),
        "recording_status" => json(hub.recording_status()),
        _ => panic!("a shared case uses {cmd}; add it here"),
    }
}

/// Like Vitest's `toMatchObject`: objects may have more, lists may not.
fn matches(value: &Value, expected: &Value) -> bool {
    match (value, expected) {
        (Value::Object(v), Value::Object(e)) => e.iter().all(|(k, e)| v.get(k).is_some_and(|v| matches(v, e))),
        (Value::Array(v), Value::Array(e)) => v.len() == e.len() && v.iter().zip(e).all(|(v, e)| matches(v, e)),
        (Value::Number(v), Value::Number(e)) => (v.as_f64().unwrap() - e.as_f64().unwrap()).abs() < 1e-3,
        _ => value == expected,
    }
}

#[test]
fn the_hub_answers_the_shared_cases() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for case in cases.as_array().unwrap() {
        let tmp = tempfile::tempdir().unwrap();
        let hub = hub_on(tmp.path(), &Simulator::with_defaults());
        hub.connect();
        hub.refresh_source();
        for step in case["steps"].as_array().unwrap() {
            let answer = match run(&hub, step[0].as_str().unwrap(), &step[1]) {
                Ok(value) => json!({ "ok": value }),
                Err(e) => json!({ "error": e.kind }),
            };
            // A step without a result only has to succeed.
            let fine = match step.get(2) {
                Some(expected) => matches(&answer, expected),
                None => answer.get("ok").is_some(),
            };
            assert!(fine, "{}: {step}\nanswered {answer:#}", case["name"]);
        }
    }
}
