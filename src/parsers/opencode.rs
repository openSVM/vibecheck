// OpenCode log parser
// OpenCode uses XDG-compliant paths:
// - Data: ~/.local/share/opencode/ (storage/, log/, snapshot/, tool-output/)
// - Config: ~/.config/opencode/ (opencode.json)
// - State: ~/.local/state/opencode/ (prompt-history.jsonl, kv.json)
// - Cache: ~/.cache/opencode/

use super::{EntryCategory, LogEntry, LogLevel, LogMetadata, LogParser, ParsedLog};
use crate::models::AiTool;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use walkdir::WalkDir;

pub struct OpenCodeParser;

impl LogParser for OpenCodeParser {
    fn can_parse(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy().to_lowercase();
        path_str.contains("/opencode/") || path_str.contains("\\opencode\\")
    }

    fn parse(&self, path: &Path) -> Result<ParsedLog> {
        let mut entries = Vec::new();
        let mut oldest: Option<DateTime<Utc>> = None;
        let mut newest: Option<DateTime<Utc>> = None;

        // Handle different OpenCode file types
        if path.is_file() {
            let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

            match filename {
                // Prompt history (JSONL format)
                "prompt-history.jsonl" => {
                    parse_jsonl_file(path, &mut entries, &mut oldest, &mut newest)?;
                }
                // Session/message/part JSON files
                _ if filename.ends_with(".json") => {
                    if let Ok(content) = fs::read_to_string(path) {
                        if let Ok(json) = serde_json::from_str::<Value>(&content) {
                            if let Some(entry) = parse_opencode_json(&json) {
                                if let Some(ts) = entry.timestamp {
                                    oldest = Some(oldest.map_or(ts, |o| o.min(ts)));
                                    newest = Some(newest.map_or(ts, |n| n.max(ts)));
                                }
                                entries.push(entry);
                            }
                        }
                    }
                }
                _ => {}
            }
        } else if path.is_dir() {
            // Scan directory for session/message/part files
            let path_str = path.to_string_lossy();

            if path_str.contains("storage") {
                // Parse storage directory structure
                parse_storage_directory(path, &mut entries, &mut oldest, &mut newest)?;
            } else if path_str.contains("log") {
                // Parse log directory
                parse_log_directory(path, &mut entries, &mut oldest, &mut newest)?;
            }
        }

        let file_size = if path.is_file() {
            fs::metadata(path).map(|m| m.len()).unwrap_or(0)
        } else {
            calculate_dir_size(path)
        };

        let entry_count = entries.len();

        Ok(ParsedLog {
            tool: AiTool::OpenCode,
            entries,
            metadata: LogMetadata {
                file_size,
                entry_count,
                date_range: (oldest, newest),
            },
        })
    }
}

fn parse_jsonl_file(
    path: &Path,
    entries: &mut Vec<LogEntry>,
    oldest: &mut Option<DateTime<Utc>>,
    newest: &mut Option<DateTime<Utc>>,
) -> Result<()> {
    let file = fs::File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        if let Ok(json) = serde_json::from_str::<Value>(&line) {
            if let Some(entry) = parse_prompt_history_entry(&json) {
                if let Some(ts) = entry.timestamp {
                    *oldest = Some(oldest.map_or(ts, |o| o.min(ts)));
                    *newest = Some(newest.map_or(ts, |n| n.max(ts)));
                }
                entries.push(entry);
            }
        }
    }

    Ok(())
}

fn parse_prompt_history_entry(json: &Value) -> Option<LogEntry> {
    // OpenCode prompt history format: {"prompt": "...", "timestamp": "..."}
    let timestamp = json
        .get("timestamp")
        .or_else(|| json.get("time"))
        .or_else(|| json.get("ts"))
        .and_then(|v| {
            if let Some(s) = v.as_str() {
                DateTime::parse_from_rfc3339(s)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            } else if let Some(ms) = v.as_i64() {
                DateTime::from_timestamp_millis(ms).map(|dt| dt.with_timezone(&Utc))
            } else {
                None
            }
        });

    let message = json
        .get("prompt")
        .or_else(|| json.get("text"))
        .or_else(|| json.get("content"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    Some(LogEntry {
        timestamp,
        level: LogLevel::Info,
        message,
        category: EntryCategory::UserPrompt,
    })
}

fn parse_opencode_json(json: &Value) -> Option<LogEntry> {
    // Parse OpenCode session/message/part JSON files
    // Session format: {id, projectID, time: {created, initialized}, summary: {additions, deletions}}
    // Message format: {id, role, content, timestamp, ...}
    // Part format: {id, type, content, ...}

    let timestamp = json
        .get("timestamp")
        .or_else(|| json.get("time").and_then(|t| t.get("created")))
        .and_then(|v| {
            if let Some(s) = v.as_str() {
                DateTime::parse_from_rfc3339(s)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            } else if let Some(ms) = v.as_i64() {
                DateTime::from_timestamp_millis(ms).map(|dt| dt.with_timezone(&Utc))
            } else {
                None
            }
        });

    // Determine category based on role or type
    let role = json.get("role").and_then(|v| v.as_str()).unwrap_or("");
    let msg_type = json.get("type").and_then(|v| v.as_str()).unwrap_or("");

    let category = if role == "user" || msg_type == "user" {
        EntryCategory::UserPrompt
    } else if role == "assistant" || msg_type == "assistant" {
        EntryCategory::AssistantResponse
    } else if msg_type == "tool" || json.get("tool_calls").is_some() {
        EntryCategory::ToolUse
    } else if json.get("error").is_some() {
        EntryCategory::Error
    } else {
        EntryCategory::SystemEvent
    };

    let message = json
        .get("content")
        .or_else(|| json.get("message"))
        .or_else(|| json.get("text"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let level = if json.get("error").is_some() {
        LogLevel::Error
    } else {
        LogLevel::Info
    };

    Some(LogEntry {
        timestamp,
        level,
        message,
        category,
    })
}

fn parse_storage_directory(
    path: &Path,
    entries: &mut Vec<LogEntry>,
    oldest: &mut Option<DateTime<Utc>>,
    newest: &mut Option<DateTime<Utc>>,
) -> Result<()> {
    // OpenCode storage structure:
    // storage/
    //   session/{projectID}/{sessionID}.json
    //   message/{sessionID}/{messageID}.json
    //   part/{messageID}/{partID}.json
    //   project/{projectID}.json
    //   todo/*.json

    for entry in WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let file_path = entry.path();
        if file_path.extension().and_then(|e| e.to_str()) == Some("json") {
            if let Ok(content) = fs::read_to_string(file_path) {
                if let Ok(json) = serde_json::from_str::<Value>(&content) {
                    if let Some(log_entry) = parse_opencode_json(&json) {
                        if let Some(ts) = log_entry.timestamp {
                            *oldest = Some(oldest.map_or(ts, |o| o.min(ts)));
                            *newest = Some(newest.map_or(ts, |n| n.max(ts)));
                        }
                        entries.push(log_entry);
                    }
                }
            }
        }
    }

    Ok(())
}

fn parse_log_directory(
    path: &Path,
    entries: &mut Vec<LogEntry>,
    oldest: &mut Option<DateTime<Utc>>,
    newest: &mut Option<DateTime<Utc>>,
) -> Result<()> {
    // Parse log files in the log directory
    for entry in WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let file_path = entry.path();
        if let Some(ext) = file_path.extension().and_then(|e| e.to_str()) {
            if ext == "log" || ext == "jsonl" {
                if let Ok(file) = fs::File::open(file_path) {
                    let reader = BufReader::new(file);
                    for line in reader.lines().take(1000) {
                        // Limit to first 1000 lines
                        if let Ok(line) = line {
                            if line.trim().is_empty() {
                                continue;
                            }

                            // Try to parse as JSON first
                            if let Ok(json) = serde_json::from_str::<Value>(&line) {
                                if let Some(log_entry) = parse_log_json_entry(&json) {
                                    if let Some(ts) = log_entry.timestamp {
                                        *oldest = Some(oldest.map_or(ts, |o| o.min(ts)));
                                        *newest = Some(newest.map_or(ts, |n| n.max(ts)));
                                    }
                                    entries.push(log_entry);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn parse_log_json_entry(json: &Value) -> Option<LogEntry> {
    let timestamp = json
        .get("time")
        .or_else(|| json.get("timestamp"))
        .or_else(|| json.get("ts"))
        .and_then(|v| {
            if let Some(s) = v.as_str() {
                DateTime::parse_from_rfc3339(s)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            } else if let Some(ms) = v.as_i64() {
                DateTime::from_timestamp_millis(ms).map(|dt| dt.with_timezone(&Utc))
            } else {
                None
            }
        });

    let level_str = json
        .get("level")
        .or_else(|| json.get("severity"))
        .and_then(|v| v.as_str())
        .unwrap_or("info")
        .to_lowercase();

    let level = match level_str.as_str() {
        "error" | "err" | "fatal" => LogLevel::Error,
        "warn" | "warning" => LogLevel::Warn,
        "debug" | "trace" => LogLevel::Debug,
        _ => LogLevel::Info,
    };

    let message = json
        .get("msg")
        .or_else(|| json.get("message"))
        .or_else(|| json.get("text"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let category = if message.to_lowercase().contains("error") {
        EntryCategory::Error
    } else {
        EntryCategory::SystemEvent
    };

    Some(LogEntry {
        timestamp,
        level,
        message,
        category,
    })
}

fn calculate_dir_size(path: &Path) -> u64 {
    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

/// Analyze OpenCode logs and return statistics
pub fn analyze_opencode_logs(opencode_dir: &Path) -> Result<OpenCodeAnalysis> {
    let mut analysis = OpenCodeAnalysis::default();

    // Check storage directory
    let storage_dir = opencode_dir.join("storage");
    if storage_dir.exists() {
        // Count sessions
        let session_dir = storage_dir.join("session");
        if session_dir.exists() {
            for project_entry in fs::read_dir(&session_dir)?.filter_map(|e| e.ok()) {
                if project_entry.path().is_dir() {
                    analysis.project_count += 1;
                    analysis.session_count += fs::read_dir(project_entry.path())?
                        .filter_map(|e| e.ok())
                        .count();
                }
            }
        }

        // Count messages
        let message_dir = storage_dir.join("message");
        if message_dir.exists() {
            for session_entry in fs::read_dir(&message_dir)?.filter_map(|e| e.ok()) {
                if session_entry.path().is_dir() {
                    analysis.message_count += fs::read_dir(session_entry.path())?
                        .filter_map(|e| e.ok())
                        .count();
                }
            }
        }

        // Count parts (message parts)
        let part_dir = storage_dir.join("part");
        if part_dir.exists() {
            for msg_entry in fs::read_dir(&part_dir)?.filter_map(|e| e.ok()) {
                if msg_entry.path().is_dir() {
                    analysis.part_count += fs::read_dir(msg_entry.path())?
                        .filter_map(|e| e.ok())
                        .count();
                }
            }
        }

        // Count todos
        let todo_dir = storage_dir.join("todo");
        if todo_dir.exists() {
            analysis.todo_count = fs::read_dir(&todo_dir)?.filter_map(|e| e.ok()).count();
        }
    }

    // Check log directory
    let log_dir = opencode_dir.join("log");
    if log_dir.exists() {
        analysis.log_file_count = fs::read_dir(&log_dir)?.filter_map(|e| e.ok()).count();
    }

    // Check snapshot directory
    let snapshot_dir = opencode_dir.join("snapshot");
    if snapshot_dir.exists() {
        analysis.snapshot_count = fs::read_dir(&snapshot_dir)?.filter_map(|e| e.ok()).count();
    }

    // Estimate tokens from message files
    let parser = OpenCodeParser;
    if let Ok(parsed) = parser.parse(&storage_dir) {
        let total_chars: usize = parsed.entries.iter().map(|e| e.message.len()).sum();
        analysis.estimated_tokens = (total_chars / 4) as u64; // 1 token ≈ 4 chars
    }

    Ok(analysis)
}

#[derive(Debug, Clone, Default)]
pub struct OpenCodeAnalysis {
    pub project_count: usize,
    pub session_count: usize,
    pub message_count: usize,
    pub part_count: usize,
    pub todo_count: usize,
    pub log_file_count: usize,
    pub snapshot_count: usize,
    pub estimated_tokens: u64,
}
