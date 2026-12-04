//! The dev mode capture: the structure of a message, and with the detail on, every byte, the text and the addresses.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use odd_agent::{Observation, RawChunk, Recorded, Recorder, describe_message, describe_raw};
use odd_decode::Direction;
use odd_wire::Envelope;
use odd_wire::testkit::field_packed;
use odd_wire::testkit::{field_bytes, field_message, field_varint};
use serde_json::Value;
use time::macros::datetime;

fn observation(payload: Vec<u8>) -> Observation {
    Observation {
        direction: Direction::ToClient,
        envelope: Envelope {
            type_name: "abc".to_owned(),
            payload,
        },
        at: datetime!(2026-11-27 10:15:30 UTC),
        endpoints: None,
    }
}

fn parsed(observation: &Observation) -> Value {
    serde_json::from_str(&describe_message(observation, false).unwrap()).unwrap()
}

#[test]
fn a_line_names_the_time_the_direction_the_type_and_the_size() {
    let line = parsed(&observation(field_varint(1, 96_134)));
    assert_eq!(line["time"], "2026-11-27T10:15:30Z");
    assert_eq!(line["direction"], "server_to_client");
    assert_eq!(line["type"], "abc");
    assert_eq!(line["size"], 4);
}

#[test]
fn integers_and_nested_messages_keep_their_numbers() {
    let inner = [field_varint(2, 96_134), field_varint(3, 7)].concat();
    let line = parsed(&observation(field_message(1, &[inner])));
    let outer = &line["fields"][0];
    assert_eq!(
        (outer["number"].as_u64(), outer["wire_type"].as_u64()),
        (Some(1), Some(2))
    );
    assert_eq!(outer["fields"][0]["value"], 96_134);
    assert_eq!(outer["fields"][1]["number"], 3);
}

#[test]
fn text_is_never_written_only_its_length() {
    // "Meta Partage" is not a protobuf message: only its length is kept.
    let text = b"Meta Partage";
    let described = describe_message(&observation(field_bytes(4, text)), false).unwrap();
    assert!(!described.contains("Meta"));
    assert!(described.contains("\"length\":12"));
}

#[test]
fn the_recorder_writes_one_line_per_message_in_a_file_named_after_the_time() {
    let directory = std::env::temp_dir().join(format!("odd-capture-test-{}", std::process::id()));
    let mut recorder = Recorder::create(&directory, datetime!(2026-11-27 10:15:30 UTC)).unwrap();
    assert!(recorder.path().ends_with("capture-2026-11-27-10-15-30.jsonl"));
    for number in [1, 2] {
        let outcome = recorder.record(&observation(field_varint(1, number))).unwrap();
        assert_eq!(outcome, Recorded::Written);
    }
    let text = std::fs::read_to_string(recorder.path()).unwrap();
    assert_eq!(text.lines().count(), 2);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_detailed_type_also_gives_the_bytes_and_the_packed_numbers_of_opaque_fields() {
    let payload = [field_packed(2, &[96_134, 43_298, 7]), field_bytes(3, b"Meta")].concat();
    let line: Value = serde_json::from_str(&describe_message(&observation(payload), true).unwrap()).unwrap();
    let numbers = &line["fields"][0];
    assert_eq!(numbers["packed"], serde_json::json!([96_134, 43_298, 7]));
    assert!(numbers["hex"].as_str().unwrap().starts_with("86"), "{numbers}");
    assert_eq!(line["fields"][1]["hex"], "4d657461");
}

#[test]
fn the_recorder_details_every_type() {
    let directory = std::env::temp_dir().join(format!("odd-capture-detail-{}", std::process::id()));
    let mut recorder = Recorder::create(&directory, datetime!(2026-11-27 10:15:30 UTC)).unwrap();
    recorder.record(&observation(field_bytes(3, b"Meta"))).unwrap();
    let mut other = observation(field_bytes(3, b"Meta"));
    other.envelope.type_name = "zzz".to_owned();
    recorder.record(&other).unwrap();
    let text = std::fs::read_to_string(recorder.path()).unwrap();
    assert!(text.lines().all(|line| line.contains("4d657461")), "{text}");
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn the_detail_keeps_the_whole_payload_and_the_text_of_every_field_without_a_limit() {
    let long = "Bonjour ".repeat(40);
    let payload = field_bytes(4, long.as_bytes());
    let line: Value = serde_json::from_str(&describe_message(&observation(payload.clone()), true).unwrap()).unwrap();
    let hex: String = payload.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(line["hex"], hex.as_str());
    assert_eq!(line["fields"][0]["text"], long.as_str());
    assert_eq!(line["fields"][0]["hex"].as_str().unwrap().len(), long.len() * 2);
}

#[test]
fn a_line_names_the_addresses_of_the_connection_when_they_are_known() {
    let mut seen = observation(field_varint(1, 1));
    seen.endpoints = Some(("192.168.1.20:51234".parse().unwrap(), "34.12.8.9:5555".parse().unwrap()));
    let line = parsed(&seen);
    assert_eq!(line["client"], "192.168.1.20:51234");
    assert_eq!(line["server"], "34.12.8.9:5555");
    assert!(parsed(&observation(field_varint(1, 1))).get("client").is_none());
}

#[test]
fn the_raw_bytes_of_a_connection_are_written_with_their_hex_and_their_text() {
    let chunk = RawChunk {
        direction: Direction::ToServer,
        bytes: b"hello chat".to_vec(),
        endpoints: Some(("10.0.0.2:40000".parse().unwrap(), "10.0.0.9:5555".parse().unwrap())),
        at: datetime!(2026-11-27 10:15:30 UTC),
    };
    let line: Value = serde_json::from_str(&describe_raw(&chunk).unwrap()).unwrap();
    assert_eq!(
        (line["kind"].as_str(), line["direction"].as_str()),
        (Some("stream"), Some("client_to_server"))
    );
    assert_eq!(line["hex"], "68656c6c6f2063686174");
    assert_eq!(line["text"], "hello chat");
    assert_eq!(line["client"], "10.0.0.2:40000");
}
