//! Rows for the `chat` database, in the layout schema.sql describes
//!
//! Hashes follow the proxy's chathistory package: content is JSON with sorted keys and no HTML
//! escaping, a content hash is the first 16 bytes of its SHA-256 in hex, and a node hashes its
//! parent node and its message. serde_json escapes a few control characters differently from Go's
//! encoder, so the same message could hash differently in the two; that costs nothing here,
//! since Antigravity's messages never pass through the proxy

use std::collections::HashSet;
use std::rc::Rc;

use chrono::DateTime;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// JSON with sorted keys and no HTML escaping, which serde_json's default map gives
pub fn canonical(value: &Value) -> String {
    serde_json::to_string(value).expect("a JSON value always serializes")
}

pub fn content_hash(content: &str) -> String {
    hex::encode(&Sha256::digest(content.as_bytes())[..16])
}

pub fn node_hash(parent: &str, message_hash: &str) -> String {
    content_hash(&format!("{parent}:{message_hash}"))
}

/// ClickHouse's DateTime64(3) text form, in UTC
fn clickhouse_time(ms: i64) -> String {
    DateTime::from_timestamp_millis(ms)
        .unwrap_or_default()
        .format("%Y-%m-%d %H:%M:%S%.3f")
        .to_string()
}

#[derive(Serialize)]
struct BlobRow<'a> {
    hash: &'a str,
    kind: &'a str,
    format: &'a str,
    bytes: usize,
    content: &'a str,
    first_seen: &'a str,
}

#[derive(Serialize)]
struct NodeRow<'a> {
    session_id: &'a str,
    depth: u32,
    node: &'a str,
    parent: &'a str,
    role: &'a str,
    message: &'a str,
    request_id: &'a str,
    ts: &'a str,
}

#[derive(Serialize)]
struct RequestRow<'a> {
    ts: &'a str,
    request_id: &'a str,
    source: &'a str,
    session_id: &'a str,
    parent_session_id: &'a str,
    format: &'a str,
    provider: &'a str,
    model: &'a str,
    response_model: &'a str,
    auth_id: &'a str,
    reasoning_effort: &'a str,
    stream: bool,
    failed: bool,
    status_code: u16,
    error: &'a str,
    latency_ms: u32,
    ttft_ms: u32,
    input_tokens: u64,
    cache_read_tokens: u64,
    cache_write_tokens: u64,
    output_tokens: u64,
    reasoning_tokens: u64,
    system: &'a str,
    tools: &'a str,
    leaf: &'a str,
    message_count: u32,
    params: &'a str,
    response: &'a str,
}

/// The conversation a call belongs to
pub struct Session {
    pub source: Source,
    pub id: String,
    pub parent_id: String,
    /// Account identifier when known
    pub auth_id: String,
}

/// NDJSON waiting for upload, one buffer per table
#[derive(Default)]
pub struct Tables {
    pub blobs: Vec<u8>,
    pub nodes: Vec<u8>,
    pub requests: Vec<u8>,
}

impl Tables {
    pub fn byte_len(&self) -> usize {
        self.blobs.len() + self.nodes.len() + self.requests.len()
    }

    /// The tables in upload order: a request's blobs and nodes land before it does
    pub fn in_order(&self) -> [(&'static str, &[u8]); 3] {
        [
            ("blobs", &self.blobs),
            ("nodes", &self.nodes),
            ("requests", &self.requests),
        ]
    }
}

fn push_row(buffer: &mut Vec<u8>, row: &impl Serialize) {
    serde_json::to_writer(&mut *buffer, row).expect("rows always serialize");
    buffer.push(b'\n');
}

/// One call's request row, built before anything is written so an upload can tell whether it
/// already sent the call
pub struct Request {
    line: Vec<u8>,
    /// The row's content hash, which stays the same across runs and builds
    pub digest: String,
}

impl Request {
    pub fn new(session: &Session, call: &Call) -> Self {
        let ts = clickhouse_time(call.ts_ms);
        let leaf = call
            .history
            .last()
            .map(|entry| entry.node.as_str())
            .unwrap_or_default();
        let row = RequestRow {
            ts: &ts,
            request_id: &call.request_id,
            source: session.source.name(),
            session_id: &session.id,
            parent_session_id: &session.parent_id,
            format: session.source.format(),
            provider: session.source.name(),
            model: &call.model,
            response_model: &call.response_model,
            auth_id: &session.auth_id,
            reasoning_effort: &call.reasoning_effort,
            // Antigravity calls streamGenerateContent
            stream: true,
            failed: call.failed,
            status_code: call.status_code,
            error: &call.error,
            latency_ms: clamp_u32(call.latency_ms),
            ttft_ms: clamp_u32(call.ttft_ms),
            input_tokens: call.input_tokens,
            cache_read_tokens: call.cache_read_tokens,
            cache_write_tokens: call.cache_write_tokens,
            output_tokens: call.output_tokens,
            reasoning_tokens: call.reasoning_tokens,
            system: blob_ref(call.system.as_deref()),
            tools: blob_ref(call.tools.as_deref()),
            leaf,
            message_count: call.history.last().map_or(0, |entry| entry.depth),
            params: &call.params,
            response: &call.response,
        };

        let mut line = Vec::new();
        push_row(&mut line, &row);
        let digest = content_hash(&String::from_utf8_lossy(&line));
        Self { line, digest }
    }
}

/// Builds rows, skipping content and nodes it already wrote. The watcher keeps one for its whole
/// run, so a busy conversation's next upload carries only new messages; which calls to write is
/// the caller's decision, and rows repeated across runs are collapsed by the tables'
/// ReplacingMergeTree keys
#[derive(Default)]
pub struct Recorder {
    blobs: HashSet<String>,
    nodes: HashSet<String>,
    pub tables: Tables,
    pub request_count: usize,
    pub node_count: usize,
    pub blob_count: usize,
}

impl Recorder {
    /// Adds one call's rows: its request, and the blobs and nodes it refers to
    pub fn add(&mut self, session: &Session, call: &Call, request: Request) {
        let session_id = session.id.as_str();
        let ts = clickhouse_time(call.ts_ms);
        if let Some(system) = call.system.as_deref() {
            self.blob(session, "system", system, &ts);
        }
        if let Some(tools) = call.tools.as_deref() {
            self.blob(session, "tools", tools, &ts);
        }

        for entry in &call.history {
            self.blob(session, "message", &entry.message, &ts);
            if !self.nodes.insert(format!("{session_id}|{}", entry.node)) {
                continue;
            }

            self.node_count += 1;
            let row = NodeRow {
                session_id,
                depth: entry.depth,
                node: &entry.node,
                parent: &entry.parent,
                role: &entry.role,
                message: &entry.message.hash,
                request_id: &call.request_id,
                ts: &ts,
            };
            push_row(&mut self.tables.nodes, &row);
        }

        self.tables.requests.extend_from_slice(&request.line);
        self.request_count += 1;
    }

    /// Writes a blob unless this run already did; empty content has no blob, as in the proxy
    fn blob(&mut self, session: &Session, kind: &str, content: &Content, ts: &str) {
        if blob_ref(Some(content)).is_empty() {
            return;
        }

        if self.blobs.insert(content.hash.clone()) {
            self.blob_count += 1;
            let row = BlobRow {
                hash: &content.hash,
                kind,
                format: session.source.format(),
                bytes: content.text.len(),
                content: &content.text,
                first_seen: ts,
            };
            push_row(&mut self.tables.blobs, &row);
        }
    }

    /// Hands over the buffered rows, keeping what was written for deduplication
    pub fn take(&mut self) -> Tables {
        std::mem::take(&mut self.tables)
    }
}

/// The hash a row refers to content by, or an empty string for empty content, which the proxy
/// stores as no blob
fn blob_ref(content: Option<&Content>) -> &str {
    match content {
        Some(content) if !matches!(content.text.as_str(), "" | "null" | "[]" | "{}" | "\"\"") => {
            &content.hash
        }
        _ => "",
    }
}

fn clamp_u32(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}
#[derive(Clone, Copy)]
pub enum Source {
    Antigravity,
    Cursor,
}
impl Source {
    fn name(self) -> &'static str {
        match self {
            Self::Antigravity => "antigravity",
            Self::Cursor => "cursor",
        }
    }
    fn format(self) -> &'static str {
        match self {
            Self::Antigravity => "gemini",
            Self::Cursor => "cursor",
        }
    }
}
/// A piece of content in its stored form, with its hash
pub struct Content {
    pub text: String,
    pub hash: String,
}

impl Content {
    pub fn new(value: &Value) -> Self {
        let text = canonical(value);
        let hash = content_hash(&text);
        Self { text, hash }
    }
}

/// One message at its position in a conversation
pub struct Entry {
    pub role: String,
    pub message: Content,
    pub node: String,
    pub parent: String,
    pub depth: u32,
}

/// One model call or Cursor run, ready to become rows
pub struct Call {
    /// Provider sequence number within the conversation
    pub index: u32,
    pub request_id: String,
    pub ts_ms: i64,
    pub model: String,
    pub response_model: String,
    pub reasoning_effort: String,
    pub failed: bool,
    pub status_code: u16,
    pub error: String,
    pub latency_ms: i64,
    pub ttft_ms: i64,
    /// Prompt tokens including cache reads
    pub input_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub output_tokens: u64,
    pub reasoning_tokens: u64,
    pub system: Option<Rc<Content>>,
    pub tools: Option<Rc<Content>>,
    /// the request's conversation, oldest first
    pub history: Vec<Rc<Entry>>,
    pub params: String,
    /// Empty for a failed call
    pub response: String,
}

pub fn push_message(entries: &mut Vec<Rc<Entry>>, role: String, value: &Value) {
    let message = Content::new(value);
    let parent = entries
        .last()
        .map(|entry| entry.node.clone())
        .unwrap_or_default();
    let node = node_hash(&parent, &message.hash);
    let depth = u32::try_from(entries.len() + 1).unwrap_or(u32::MAX);
    entries.push(Rc::new(Entry {
        role,
        message,
        node,
        parent,
        depth,
    }));
}
