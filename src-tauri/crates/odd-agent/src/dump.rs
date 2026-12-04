//! What the dev capture adds to a message: where it travelled, its whole bytes, the text it holds,
//! and the raw bytes of each connection (before they are cut into messages).
//!
//! Nothing is hidden here on purpose: addresses, chat lines and names are written as they came. The capture is the
//! developer's own, off by default, and the file stays on the developer's PC.

use std::io;
use std::net::SocketAddr;

use odd_decode::Direction;
use serde_json::{Map, Value as Json, json};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::discovery::{Recorded, Recorder};

/// The client and the server addresses of a connection.
pub type Endpoints = (SocketAddr, SocketAddr);

/// The bytes of one direction of a connection, as they came out of the TCP reassembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawChunk {
    /// Which way they travelled.
    pub direction: Direction,
    /// The bytes.
    pub bytes: Vec<u8>,
    /// The connection.
    pub endpoints: Option<Endpoints>,
    /// When they were seen.
    pub at: OffsetDateTime,
}

/// All the bytes in hexadecimal.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The bytes as text when they are readable (valid UTF-8, with no control character other than a line break or a tab).
pub(crate) fn text_of(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let readable = !text.is_empty() && text.chars().all(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'));
    readable.then(|| text.to_owned())
}

/// Adds `client` and `server` to a line when the connection is known.
pub(crate) fn add_endpoints(node: &mut Map<String, Json>, endpoints: Option<Endpoints>) {
    if let Some((client, server)) = endpoints {
        node.insert("client".to_owned(), json!(client.to_string()));
        node.insert("server".to_owned(), json!(server.to_string()));
    }
}

fn direction_name(direction: Direction) -> &'static str {
    match direction {
        Direction::ToServer => "client_to_server",
        Direction::ToClient => "server_to_client",
    }
}

/// The JSON line of raw connection bytes.
pub fn describe_raw(chunk: &RawChunk) -> Result<String, serde_json::Error> {
    let mut node = Map::new();
    node.insert("time".to_owned(), json!(chunk.at.format(&Rfc3339).unwrap_or_default()));
    node.insert("kind".to_owned(), json!("stream"));
    node.insert("direction".to_owned(), json!(direction_name(chunk.direction)));
    add_endpoints(&mut node, chunk.endpoints);
    node.insert("size".to_owned(), json!(chunk.bytes.len()));
    node.insert("hex".to_owned(), json!(hex(&chunk.bytes)));
    if let Some(text) = text_of(&chunk.bytes) {
        node.insert("text".to_owned(), json!(text));
    }
    serde_json::to_string(&Json::Object(node))
}

impl Recorder {
    /// Appends the raw bytes of a connection, unless the file is full.
    pub fn record_raw(&mut self, chunk: &RawChunk) -> io::Result<Recorded> {
        let line = describe_raw(chunk).map_err(io::Error::other)?;
        self.write_line(&line)
    }
}

/// The name of a direction, for the lines of messages.
pub(crate) fn direction_label(direction: Direction) -> &'static str {
    direction_name(direction)
}
