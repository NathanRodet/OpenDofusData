//! Follows every game connection from raw frames to decoded objects.

use std::collections::HashMap;

use odd_decode::{Decoded, Decoder, Direction};
use odd_tcp::{FlowId, Reassembler, Side, StreamEvent, parse_ethernet_frame};
use odd_wire::EnvelopeExtractor;
use time::OffsetDateTime;

use crate::discovery::Observation;
use crate::dump::{Endpoints, RawChunk};

/// Where the messages of a connection are kept for the dev capture, and which connection it is.
struct Recording<'a> {
    into: &'a mut Vec<Observation>,
    endpoints: Option<Endpoints>,
}

/// What is remembered about one connection: the messages being cut out of each direction, and the decoder.
#[derive(Debug, Default)]
struct Session {
    to_server: EnvelopeExtractor,
    to_client: EnvelopeExtractor,
    decoder: Decoder,
}

impl Session {
    fn extractor(&mut self, from: Side) -> &mut EnvelopeExtractor {
        match from {
            Side::Client => &mut self.to_server,
            Side::Server => &mut self.to_client,
        }
    }

    /// Cuts the messages out of `bytes` and decodes them in the order they came.
    fn feed(
        &mut self,
        from: Side,
        bytes: &[u8],
        now: OffsetDateTime,
        out: &mut Decoded,
        mut seen: Option<Recording<'_>>,
    ) {
        let direction = if from == Side::Client {
            Direction::ToServer
        } else {
            Direction::ToClient
        };
        for envelope in self.extractor(from).feed(bytes) {
            if let Some(seen) = seen.as_mut() {
                seen.into.push(Observation {
                    direction,
                    envelope: envelope.clone(),
                    at: now,
                    endpoints: seen.endpoints,
                });
            }
            let decoded = self.decoder.handle(direction, &envelope, now);
            out.payloads.extend(decoded.payloads);
            out.issues.extend(decoded.issues);
        }
    }
}

/// Turns captured Ethernet frames into decoded objects.
#[derive(Debug)]
pub struct Pipeline {
    server_port: u16,
    reassembler: Reassembler,
    sessions: HashMap<FlowId, Session>,
    recording: bool,
    observed: Vec<Observation>,
    raw: Vec<RawChunk>,
}

impl Pipeline {
    /// A pipeline for the connections to or from `server_port`.
    pub fn new(server_port: u16) -> Self {
        Self {
            server_port,
            reassembler: Reassembler::new(),
            sessions: HashMap::new(),
            recording: false,
            observed: Vec::new(),
            raw: Vec::new(),
        }
    }

    /// Whether every game message seen is kept for `take_observed` (the dev mode capture).
    pub fn set_recording(&mut self, on: bool) {
        self.recording = on;
    }

    /// The messages seen since the last call, in the order they came. Empty unless recording is on.
    pub fn take_observed(&mut self) -> Vec<Observation> {
        std::mem::take(&mut self.observed)
    }

    /// The bytes of every connection seen since the last call, as they came out of the TCP reassembly (before they are
    /// cut into messages). Empty unless recording is on.
    pub fn take_raw(&mut self) -> Vec<RawChunk> {
        std::mem::take(&mut self.raw)
    }

    /// Takes one captured frame and returns the objects it completed. Frames that are not the game are ignored.
    pub fn handle_frame(&mut self, frame: &[u8], now: OffsetDateTime) -> Decoded {
        let mut out = Decoded::default();
        let Some(segment) = parse_ethernet_frame(frame, self.server_port) else {
            return out;
        };
        for event in self.reassembler.push(segment) {
            self.apply(event, now, &mut out);
        }
        out
    }

    fn apply(&mut self, event: StreamEvent, now: OffsetDateTime, out: &mut Decoded) {
        match event {
            StreamEvent::Data { flow, from, bytes } => {
                let endpoints = self.recording.then(|| self.reassembler.endpoints(flow)).flatten();
                if self.recording {
                    self.keep_raw(from, &bytes, endpoints, now);
                }
                let seen = self.recording.then_some(Recording {
                    into: &mut self.observed,
                    endpoints,
                });
                self.sessions
                    .entry(flow)
                    .or_default()
                    .feed(from, &bytes, now, out, seen)
            }
            StreamEvent::Gap { flow, from } => self.sessions.entry(flow).or_default().extractor(from).reset(),
            StreamEvent::Closed { flow } => {
                self.sessions.remove(&flow);
            }
        }
    }

    fn keep_raw(&mut self, from: Side, bytes: &[u8], endpoints: Option<Endpoints>, at: OffsetDateTime) {
        let direction = if from == Side::Client {
            Direction::ToServer
        } else {
            Direction::ToClient
        };
        self.raw.push(RawChunk {
            direction,
            bytes: bytes.to_vec(),
            endpoints,
            at,
        });
    }
}
