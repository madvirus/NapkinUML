//! MCP server: lets AI tools such as Claude Code draw in the running window.
//!
//! A small Model Context Protocol server ("Streamable HTTP" transport, answering every
//! request with plain JSON, no event streams) on `http://127.0.0.1:<port>/mcp`. Each
//! connection is read on its own thread; anything that touches the project is sent to the
//! window as a [`Cmd`] and done there between frames (see `app/mcp_host.rs`), so the model
//! is only ever changed by the window's own thread.
//!
//! `NapkinUML --mcp-stdio` ([`stdio_bridge`]) passes the same messages between standard
//! input/output and the server, for tools that start MCP servers as programs.

use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// Protocol versions this server speaks, newest first.
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];
/// Longest the window may take to do one command.
const WINDOW_WAIT: Duration = Duration::from_secs(15);
/// Largest request body read.
const BODY_LIMIT: usize = 32 * 1024 * 1024;

/// Something the window does for a tool call.
#[derive(Debug)]
pub enum Cmd {
    ListDiagrams,
    /// The diagram with this id, or the open one.
    GetDiagram(Option<u64>),
    /// Make a new diagram (no target) or replace the target diagram's content.
    Apply { diagram: Value, target: Option<u64> },
    Open(u64),
}

/// A command and where its answer goes.
pub type Call = (Cmd, Sender<Result<Value, String>>);

/// The running server; dropping it stops the server and frees the port.
pub struct Server {
    pub port: u16,
    stop: Arc<AtomicBool>,
    rx: Receiver<Call>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Listen on 127.0.0.1:`port` (only this computer can connect).
    pub fn start(port: u16, ctx: egui::Context) -> Result<Server, String> {
        let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("127.0.0.1:{port}: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel::<Call>();
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let (tx, ctx) = (tx.clone(), ctx.clone());
                        std::thread::spawn(move || serve(stream, &tx, &ctx));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                    Err(_) => std::thread::sleep(Duration::from_millis(200)),
                }
            }
        });
        Ok(Server { port, stop, rx, thread: Some(thread) })
    }

    /// The next command waiting for the window, if any.
    pub fn try_recv(&self) -> Option<Call> {
        self.rx.try_recv().ok()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

// ---------- HTTP ----------

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

/// Read one HTTP/1.1 request (headers and a Content-Length body).
fn read_request(r: &mut impl Read) -> Result<Request, String> {
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 8192];
    let head_end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if buf.len() > 64 * 1024 {
            return Err("headers too large".into());
        }
        let n = r.read(&mut chunk).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("connection closed".into());
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or("").split_whitespace();
    let method = first.next().unwrap_or("").to_string();
    let path = first.next().unwrap_or("").split('?').next().unwrap_or("").to_string();
    let headers: Vec<(String, String)> = lines.filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string())).collect();
    let len: usize = headers.iter().find(|(k, _)| k == "content-length").and_then(|(_, v)| v.parse().ok()).unwrap_or(0);
    if len > BODY_LIMIT {
        return Err("request too large".into());
    }
    let mut body = buf[head_end + 4..].to_vec();
    while body.len() < len {
        let n = r.read(&mut chunk).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("connection closed".into());
        }
        body.extend_from_slice(&chunk[..n]);
    }
    body.truncate(len);
    Ok(Request { method, path, headers, body })
}

/// A browser page on another site must not reach the server (DNS rebinding).
fn origin_allowed(origin: Option<&str>) -> bool {
    match origin {
        None => true,
        Some(o) => {
            let host = o.split("://").nth(1).unwrap_or(o);
            let host = if host.starts_with('[') { host.split(']').next().map(|h| format!("{h}]")).unwrap_or_default() } else { host.split(':').next().unwrap_or("").to_string() };
            matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]") || o == "null"
        }
    }
}

/// The HTTP answer to one request: (status, reason, JSON body or none, extra headers).
fn respond(req: &Request, tx: &Sender<Call>, ctx: &egui::Context) -> (u16, &'static str, Option<String>, Vec<(&'static str, String)>) {
    if !origin_allowed(req.header("origin")) {
        return (403, "Forbidden", Some(error(Value::Null, -32000, "Origin not allowed").to_string()), vec![]);
    }
    if req.path != "/mcp" && req.path != "/" {
        return (404, "Not Found", None, vec![]);
    }
    match req.method.as_str() {
        "POST" => {}
        "OPTIONS" => return (204, "No Content", None, vec![("Allow", "POST, OPTIONS".into())]),
        // no event stream for server messages, and no sessions to end
        _ => return (405, "Method Not Allowed", None, vec![("Allow", "POST, OPTIONS".into())]),
    }
    let msg: Value = match serde_json::from_slice(&req.body) {
        Ok(v) => v,
        Err(e) => return (400, "Bad Request", Some(error(Value::Null, -32700, &format!("Parse error: {e}")).to_string()), vec![]),
    };
    let out = match msg {
        Value::Array(list) => {
            let answers: Vec<Value> = list.iter().filter_map(|m| handle(m, tx, ctx)).collect();
            if answers.is_empty() {
                None
            } else {
                Some(Value::Array(answers))
            }
        }
        m => handle(&m, tx, ctx),
    };
    match out {
        Some(v) => (200, "OK", Some(v.to_string()), vec![]),
        None => (202, "Accepted", None, vec![]),
    }
}

fn serve(mut stream: TcpStream, tx: &Sender<Call>, ctx: &egui::Context) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let Ok(req) = read_request(&mut stream) else { return };
    let (status, reason, body, extra) = respond(&req, tx, ctx);
    let body = body.unwrap_or_default();
    let mut head = format!("HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n", body.len());
    if !body.is_empty() {
        head.push_str("Content-Type: application/json\r\n");
    }
    for (k, v) in extra {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

// ---------- JSON-RPC ----------

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn result(id: Value, r: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": r })
}

/// Answer one JSON-RPC message (`None` for notifications and responses).
fn handle(msg: &Value, tx: &Sender<Call>, ctx: &egui::Context) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let Some(method) = msg.get("method").and_then(|m| m.as_str()) else {
        // a response to something we never asked, or not a request at all
        return if msg.get("result").is_some() || msg.get("error").is_some() { None } else { Some(error(id, -32600, "Invalid Request")) };
    };
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(|v| v.as_str()).unwrap_or("");
            let version = VERSIONS.iter().find(|v| **v == asked).copied().unwrap_or(VERSIONS[0]);
            result(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "NapkinUML", "title": "NapkinUML", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": INSTRUCTIONS,
                }),
            )
        }
        "ping" => result(id, json!({})),
        "tools/list" => result(id, json!({ "tools": tools() })),
        "tools/call" => {
            let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match call_tool(name, &args, tx, ctx) {
                Ok(text) => result(id, json!({ "content": [{ "type": "text", "text": text }], "isError": false })),
                Err(ToolError::Unknown) => error(id, -32602, &format!("Unknown tool: {name}")),
                Err(ToolError::Failed(e)) => result(id, json!({ "content": [{ "type": "text", "text": e }], "isError": true })),
            }
        }
        "resources/list" => result(id, json!({ "resources": [] })),
        "prompts/list" => result(id, json!({ "prompts": [] })),
        _ => error(id, -32601, &format!("Method not found: {method}")),
    })
}

const INSTRUCTIONS: &str = "NapkinUML is a UML diagram editor running on this computer; these tools draw in its open window. \
Read the source files yourself, then call get_diagram_format once to learn the JSON format, and apply_diagram to draw. \
The person sees the result at once and can undo it in NapkinUML.";

fn tools() -> Value {
    let id_prop = json!({ "type": "integer", "description": "A diagram id from list_diagrams." });
    json!([
        {
            "name": "get_diagram_format",
            "title": "Diagram JSON format",
            "description": "Describe the JSON that apply_diagram takes: shape and connector fields, layout rules, and the shape/connector kinds each diagram kind (Class, Package, UseCase, Component, Sequence, ...) allows. Call it once before drawing.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "list_diagrams",
            "title": "List diagrams",
            "description": "List the diagrams of the project open in NapkinUML (id, name, kind, which one is open).",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "get_diagram",
            "title": "Get a diagram",
            "description": "Get a diagram's content as JSON (kind, name, shapes, connectors), in the same format apply_diagram takes. Without diagram_id, the diagram open in the window.",
            "inputSchema": { "type": "object", "properties": { "diagram_id": id_prop } },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "apply_diagram",
            "title": "Draw a diagram",
            "description": "Draw in NapkinUML. Without diagram_id, a NEW diagram is made from `diagram` (give its kind and name) and opened. With diagram_id, that diagram's WHOLE content is replaced: repeat every shape and connector that stays with the same id, add new ones with new ids, leave out the ones to delete. See get_diagram_format for the fields and layout rules; give every shape x, y, w, h so nothing overlaps.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "diagram": {
                        "type": "object",
                        "description": "{\"kind\": \"UseCase\", \"name\": \"...\", \"shapes\": [{\"id\":1,\"kind\":\"Actor\",\"x\":40,\"y\":60,\"w\":40,\"h\":80,\"name\":\"User\"}, ...], \"connectors\": [{\"id\":10,\"kind\":\"Association\",\"from\":1,\"to\":2}, ...]}"
                    },
                    "diagram_id": { "type": "integer", "description": "The diagram to replace (from list_diagrams); leave out to make a new diagram." }
                },
                "required": ["diagram"]
            }
        },
        {
            "name": "open_diagram",
            "title": "Open a diagram",
            "description": "Show a diagram in the NapkinUML window (opens its tab).",
            "inputSchema": { "type": "object", "properties": { "diagram_id": id_prop }, "required": ["diagram_id"] }
        }
    ])
}

enum ToolError {
    Unknown,
    Failed(String),
}

fn id_arg(args: &Value) -> Option<u64> {
    let v = args.get("diagram_id")?;
    v.as_u64().or_else(|| v.as_f64().filter(|f| *f >= 0.0).map(|f| f as u64)).or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

fn call_tool(name: &str, args: &Value, tx: &Sender<Call>, ctx: &egui::Context) -> Result<String, ToolError> {
    let cmd = match name {
        "get_diagram_format" => return Ok(format_text()),
        "list_diagrams" => Cmd::ListDiagrams,
        "get_diagram" => Cmd::GetDiagram(id_arg(args)),
        "open_diagram" => Cmd::Open(id_arg(args).ok_or_else(|| ToolError::Failed("diagram_id is required.".into()))?),
        "apply_diagram" => {
            let d = match args.get("diagram") {
                Some(Value::Object(_)) => args["diagram"].clone(),
                // some clients send the object as a JSON string
                Some(Value::String(s)) => serde_json::from_str::<Value>(s).ok().filter(|v| v.is_object()).ok_or_else(|| ToolError::Failed("`diagram` is not a JSON object.".into()))?,
                _ => return Err(ToolError::Failed("`diagram` (an object with kind, name, shapes and connectors) is required.".into())),
            };
            Cmd::Apply { diagram: d, target: id_arg(args) }
        }
        _ => return Err(ToolError::Unknown),
    };
    let v = ask_window(cmd, tx, ctx).map_err(ToolError::Failed)?;
    Ok(serde_json::to_string_pretty(&v).unwrap_or_default())
}

/// Hand a command to the window and wait for its answer.
fn ask_window(cmd: Cmd, tx: &Sender<Call>, ctx: &egui::Context) -> Result<Value, String> {
    let (rtx, rrx) = channel();
    tx.send((cmd, rtx)).map_err(|_| "NapkinUML is closing.".to_string())?;
    ctx.request_repaint();
    rrx.recv_timeout(WINDOW_WAIT).map_err(|_| "NapkinUML did not answer in time (is a dialog open in its window?).".to_string())?
}

fn format_text() -> String {
    format!(
        "apply_diagram takes ONE diagram object: {{\"kind\": \"<diagram kind>\", \"name\": \"<diagram name>\", \"shapes\": [...], \"connectors\": [...]}}.\n\
Without diagram_id a new diagram is made. With diagram_id the diagram is replaced by the WHOLE object: repeat every shape and connector that stays (same id), change what is needed, add new ones with new ids, leave out the ones to delete (get_diagram gives the current content).\n\
Ids are numbers you choose, unique within the object; connectors refer to shapes by these ids.\n\n{}",
        crate::ai::format_guide()
    )
}

// ---------- standard input/output bridge ----------

/// `NapkinUML --mcp-stdio`: pass MCP messages from standard input to the running window's
/// server and its answers to standard output, one JSON message per line.
pub fn stdio_bridge(port: u16) {
    let url = format!("http://127.0.0.1:{port}/mcp");
    let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).timeout_connect(Some(Duration::from_secs(3))).timeout_global(Some(Duration::from_secs(60))).build().into();
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let id = serde_json::from_str::<Value>(&line).ok().and_then(|m| m.get("id").cloned());
        let answer = agent
            .post(&url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json, text/event-stream")
            .send(line.as_str())
            .map_err(|e| e.to_string())
            .and_then(|mut r| if r.status().as_u16() == 202 { Ok(String::new()) } else { r.body_mut().read_to_string().map_err(|e| e.to_string()) });
        let text = match answer {
            Ok(t) => t,
            Err(_) => match id {
                Some(id) => error(id, -32000, &format!("NapkinUML is not running, or its MCP server is off (Window > Application Options > MCP Server, port {port}).")).to_string(),
                None => String::new(),
            },
        };
        let text = text.trim();
        if !text.is_empty() {
            // one message per line
            let one = serde_json::from_str::<Value>(text).map(|v| v.to_string()).unwrap_or_else(|_| text.replace('\n', " "));
            let _ = writeln!(out, "{one}");
            let _ = out.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(text: &str) -> Request {
        read_request(&mut text.as_bytes()).unwrap()
    }

    fn post(body: &str) -> String {
        format!("POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len())
    }

    fn run(r: &Request) -> (u16, Option<Value>) {
        let (tx, _rx) = channel();
        let ctx = egui::Context::default();
        let (status, _, body, _) = respond(r, &tx, &ctx);
        (status, body.map(|b| serde_json::from_str(&b).unwrap()))
    }

    #[test]
    fn parses_request() {
        let r = req(&post("{\"a\":1}"));
        assert_eq!(r.method, "POST");
        assert_eq!(r.path, "/mcp");
        assert_eq!(r.header("content-type"), Some("application/json"));
        assert_eq!(r.body, b"{\"a\":1}");
    }

    #[test]
    fn initialize_and_tools() {
        let (s, v) = run(&req(&post(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#)));
        assert_eq!(s, 200);
        let v = v.unwrap();
        assert_eq!(v["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(v["result"]["serverInfo"]["name"], "NapkinUML");
        let (_, v) = run(&req(&post(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)));
        let names: Vec<String> = v.unwrap()["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert!(names.contains(&"apply_diagram".to_string()));
        let (_, v) = run(&req(&post(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_diagram_format","arguments":{}}}"#)));
        let text = v.unwrap()["result"]["content"][0]["text"].as_str().unwrap().to_string();
        assert!(text.contains("UseCase") && text.contains("Package"));
    }

    #[test]
    fn unknown_version_gets_newest() {
        let (_, v) = run(&req(&post(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#)));
        assert_eq!(v.unwrap()["result"]["protocolVersion"], VERSIONS[0]);
    }

    #[test]
    fn notifications_and_errors() {
        let (s, v) = run(&req(&post(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)));
        assert_eq!((s, v), (202, None));
        let (s, v) = run(&req(&post("{not json")));
        assert_eq!(s, 400);
        assert_eq!(v.unwrap()["error"]["code"], -32700);
        let (_, v) = run(&req(&post(r#"{"jsonrpc":"2.0","id":5,"method":"nope"}"#)));
        assert_eq!(v.unwrap()["error"]["code"], -32601);
        let (_, v) = run(&req(&post(r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"apply_diagram","arguments":{}}}"#)));
        assert_eq!(v.unwrap()["result"]["isError"], true);
        let (s, _) = run(&req("GET /mcp HTTP/1.1\r\nHost: x\r\n\r\n"));
        assert_eq!(s, 405);
    }

    #[test]
    fn origin_check() {
        assert!(origin_allowed(None));
        assert!(origin_allowed(Some("http://localhost:3000")));
        assert!(origin_allowed(Some("http://127.0.0.1")));
        assert!(origin_allowed(Some("http://[::1]:8080")));
        assert!(!origin_allowed(Some("https://evil.example")));
        assert!(!origin_allowed(Some("http://localhost.evil.example")));
        let r = req("POST /mcp HTTP/1.1\r\nOrigin: https://evil.example\r\nContent-Length: 2\r\n\r\n{}");
        assert_eq!(run(&r).0, 403);
    }

    #[test]
    fn tool_call_goes_to_the_window() {
        let (tx, rx) = channel::<Call>();
        let ctx = egui::Context::default();
        let window = std::thread::spawn(move || {
            let (cmd, reply) = rx.recv().unwrap();
            assert!(matches!(cmd, Cmd::Apply { target: None, .. }));
            reply.send(Ok(json!({ "diagram_id": 7 }))).unwrap();
        });
        let r = req(&post(r#"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"apply_diagram","arguments":{"diagram":{"kind":"UseCase","shapes":[]}}}}"#));
        let (_, _, body, _) = respond(&r, &tx, &ctx);
        window.join().unwrap();
        let v: Value = serde_json::from_str(&body.unwrap()).unwrap();
        assert!(v["result"]["content"][0]["text"].as_str().unwrap().contains("\"diagram_id\": 7"));
    }
}
