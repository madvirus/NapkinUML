//! The window's side of the MCP server: starts and stops it as the options say, and does
//! the tool calls it receives between frames.

use super::*;
use crate::mcp::{Cmd, Server};
use serde_json::{json, Value};

impl UmlApp {
    /// Start, stop or move the MCP server to match the application options.
    pub(super) fn mcp_sync(&mut self, ctx: &egui::Context) {
        let want = self.settings.mcp_enabled && self.screenshot.is_none();
        let port = self.settings.mcp_port;
        if !want {
            self.mcp = None;
            self.mcp_error = None;
            return;
        }
        if self.mcp.as_ref().map(|s| s.port) == Some(port) {
            return;
        }
        // stop the old one first: it may hold the same port
        self.mcp = None;
        match Server::start(port, ctx.clone()) {
            Ok(s) => {
                self.mcp = Some(s);
                self.mcp_error = None;
            }
            Err(e) => self.mcp_error = Some(e),
        }
    }

    /// Do the tool calls waiting from MCP clients.
    pub(super) fn mcp_poll(&mut self) {
        while let Some((cmd, reply)) = self.mcp.as_ref().and_then(|s| s.try_recv()) {
            let r = self.mcp_run(cmd);
            let _ = reply.send(r);
        }
    }

    fn mcp_run(&mut self, cmd: Cmd) -> Result<Value, String> {
        match cmd {
            Cmd::ListDiagrams => {
                let Some(p) = self.project.as_ref() else {
                    return Ok(json!({ "project": null, "diagrams": [] }));
                };
                let diagrams: Vec<Value> = p
                    .diagrams
                    .iter()
                    .map(|d| json!({ "id": d.id, "name": d.name, "kind": d.kind, "open": self.active == Some(d.id), "shapes": d.shapes.len(), "connectors": d.connectors.len() }))
                    .collect();
                Ok(json!({ "project": p.name, "file": self.path.as_ref().map(|f| f.display().to_string()), "diagrams": diagrams }))
            }
            Cmd::GetDiagram(id) => {
                let id = id.or(self.active).ok_or("No diagram is open in NapkinUML; give a diagram_id from list_diagrams.")?;
                let d = self.project.as_ref().and_then(|p| p.diagram(id)).ok_or_else(|| format!("There is no diagram with id {id}."))?;
                let v = json!({ "id": d.id, "kind": d.kind, "name": d.name, "shapes": d.shapes, "connectors": d.connectors });
                Ok(crate::ai::compact(&v))
            }
            Cmd::Open(id) => {
                let d = self.project.as_ref().and_then(|p| p.diagram(id)).ok_or_else(|| format!("There is no diagram with id {id}."))?;
                let name = d.name.clone();
                self.open_diagram(id);
                Ok(json!({ "diagram_id": id, "name": name }))
            }
            Cmd::Apply { mut diagram, target } => {
                let kind = crate::ai::kind_from(diagram.get("kind"));
                match target {
                    Some(id) => {
                        let d = self.project.as_ref().and_then(|p| p.diagram(id)).ok_or_else(|| format!("There is no diagram with id {id}."))?;
                        if let Some(k) = kind {
                            if k != d.kind {
                                return Err(format!("Diagram {id} is a {:?} diagram, not {k:?}; leave out diagram_id to make a new diagram.", d.kind));
                            }
                        }
                        diagram["new"] = json!(false);
                        diagram["kind"] = json!(d.kind);
                        self.open_diagram(id);
                    }
                    None => {
                        if kind.is_none() {
                            return Err("`diagram.kind` is missing or unknown; see get_diagram_format for the diagram kinds.".into());
                        }
                        diagram["new"] = json!(true);
                    }
                }
                let done = self.apply_diagram_value(&diagram, "MCP")?;
                let d = self.diag();
                Ok(json!({
                    "diagram_id": done.diagram,
                    "name": d.map(|d| d.name.clone()),
                    "kind": d.map(|d| d.kind),
                    "created": done.created,
                    "shapes": done.shapes,
                    "connectors": done.connectors,
                }))
            }
        }
    }
}
