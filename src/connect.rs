//! One-click MCP connectors for Claude Code, Antigravity, and OpenAI Codex.
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AgentKind {
    ClaudeCode,
    Antigravity,
    Codex,
}

impl AgentKind {
    pub const ALL: [AgentKind; 3] = [AgentKind::ClaudeCode, AgentKind::Antigravity, AgentKind::Codex];

    pub fn name(self) -> &'static str {
        match self {
            AgentKind::ClaudeCode => "Claude Code",
            AgentKind::Antigravity => "Antigravity",
            AgentKind::Codex => "Codex",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            AgentKind::ClaudeCode => "Anthropic terminal & IDE coding agent",
            AgentKind::Antigravity => "Google Deepmind AI agentic workspace",
            AgentKind::Codex => "OpenAI Codex CLI coding agent",
        }
    }
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

pub fn config_path(kind: AgentKind) -> Option<PathBuf> {
    let home = home_dir()?;
    Some(match kind {
        AgentKind::ClaudeCode => home.join(".claude.json"),
        AgentKind::Antigravity => home.join(".gemini").join("config").join("mcp_config.json"),
        AgentKind::Codex => home.join(".codex").join("config.toml"),
    })
}

/// Resolve the `directr` CLI binary path (building it if only `directr-studio` was built).
pub fn resolve_directr_bin(build_if_missing: bool) -> Result<PathBuf, String> {
    let bin_name = if cfg!(windows) { "directr.exe" } else { "directr" };
    if let Ok(cur) = std::env::current_exe() {
        let sibling = cur.with_file_name(bin_name);
        if sibling.exists() {
            return Ok(sibling);
        }
    }
    for rel in [format!("target/release/{bin_name}"), format!("target/debug/{bin_name}")] {
        let p = PathBuf::from(rel);
        if p.exists() {
            return Ok(std::fs::canonicalize(&p).unwrap_or(p));
        }
    }
    if build_if_missing {
        let status = std::process::Command::new("cargo")
            .args(["build", "--bin", "directr"])
            .status()
            .map_err(|e| format!("failed to run cargo build --bin directr: {e}"))?;
        if status.success() {
            let p = PathBuf::from(format!("target/debug/{bin_name}"));
            if p.exists() {
                return Ok(std::fs::canonicalize(&p).unwrap_or(p));
            }
        }
    }
    Ok(PathBuf::from(bin_name))
}

pub fn is_connected(kind: AgentKind) -> bool {
    let Some(path) = config_path(kind) else {
        return false;
    };
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return false;
    };
    match kind {
        AgentKind::ClaudeCode | AgentKind::Antigravity => serde_json::from_str::<Value>(&raw)
            .ok()
            .and_then(|v| v.get("mcpServers")?.get("directr").cloned())
            .is_some(),
        AgentKind::Codex => toml::from_str::<toml::Value>(&raw)
            .ok()
            .and_then(|v| v.get("mcp_servers")?.get("directr").cloned())
            .is_some(),
    }
}

pub fn connect(kind: AgentKind) -> Result<String, String> {
    let path = config_path(kind).ok_or("Could not locate user home directory")?;
    let bin = resolve_directr_bin(true)?;
    let cmd = bin.to_string_lossy().replace("\\\\?\\", "");

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }

    match kind {
        AgentKind::ClaudeCode | AgentKind::Antigravity => {
            let mut root: Value = if path.exists() {
                let raw = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                if raw.trim().is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON in {}: {e}", path.display()))?
                }
            } else {
                json!({})
            };
            let obj = root.as_object_mut().ok_or("Config root is not a JSON object")?;
            let servers = obj.entry("mcpServers").or_insert_with(|| json!({}));
            let map = servers.as_object_mut().ok_or("mcpServers is not a JSON object")?;
            let entry = if kind == AgentKind::ClaudeCode {
                json!({ "type": "stdio", "command": cmd, "args": ["mcp"] })
            } else {
                json!({ "command": cmd, "args": ["mcp"] })
            };
            map.insert("directr".into(), entry);
            let out = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
            std::fs::write(&path, out + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
        }
        AgentKind::Codex => {
            let mut root: toml::map::Map<String, toml::Value> = if path.exists() {
                let raw = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                if raw.trim().is_empty() {
                    toml::map::Map::new()
                } else {
                    toml::from_str(&raw).map_err(|e| format!("Invalid TOML in {}: {e}", path.display()))?
                }
            } else {
                toml::map::Map::new()
            };
            let servers = root
                .entry("mcp_servers")
                .or_insert_with(|| toml::Value::Table(toml::map::Map::new()));
            let tbl = servers.as_table_mut().ok_or("mcp_servers is not a TOML table")?;
            let mut entry = toml::map::Map::new();
            entry.insert("command".into(), toml::Value::String(cmd));
            entry.insert("args".into(), toml::Value::Array(vec![toml::Value::String("mcp".into())]));
            tbl.insert("directr".into(), toml::Value::Table(entry));
            let out = toml::to_string_pretty(&toml::Value::Table(root)).map_err(|e| e.to_string())?;
            std::fs::write(&path, out).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }

    Ok(format!("Connected {} ({})", kind.name(), path.display()))
}

pub fn disconnect(kind: AgentKind) -> Result<String, String> {
    let path = config_path(kind).ok_or("Could not locate user home directory")?;
    if !path.exists() {
        return Ok(format!("{} was not configured", kind.name()));
    }
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    match kind {
        AgentKind::ClaudeCode | AgentKind::Antigravity => {
            let mut root: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            if let Some(map) = root.get_mut("mcpServers").and_then(|v| v.as_object_mut()) {
                map.remove("directr");
            }
            let out = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
            std::fs::write(&path, out + "\n").map_err(|e| e.to_string())?;
        }
        AgentKind::Codex => {
            let mut root: toml::map::Map<String, toml::Value> = toml::from_str(&raw).map_err(|e| e.to_string())?;
            if let Some(tbl) = root.get_mut("mcp_servers").and_then(|v| v.as_table_mut()) {
                tbl.remove("directr");
            }
            let out = toml::to_string_pretty(&toml::Value::Table(root)).map_err(|e| e.to_string())?;
            std::fs::write(&path, out).map_err(|e| e.to_string())?;
        }
    }
    Ok(format!("Disconnected {}", kind.name()))
}
