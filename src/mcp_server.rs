// `cch mcp serve`: an MCP server over stdio (one JSON-RPC message per line), so Claude can look at the
// accounts from inside a chat. Only MCP messages may reach stdout: tools that reuse a cch command run it
// as a child process and return what it printed.
//
// Adding, removing and logging in to accounts are left out on purpose: they need a person (browser login,
// hidden API key) or throw things away.
use super::*;

/// Newest first. A client asking for another version is offered the newest.
const PROTOCOLS: &[&str] = &["2025-11-25", "2025-06-18", "2024-11-05"];
/// Name of the server in Claude Code's config (its tools show up as `mcp__cch__usage`, ...).
const NAME: &str = "cch";

const INSTRUCTIONS: &str = "cch switches Claude Code between several accounts, keeping the same conversation. \
Use these tools when the user asks about their Claude accounts, the 5-hour or 7-day limits, or which account to use. \
A running chat cannot change accounts: to switch, the user exits it and runs the command the tools give \
(e.g. `cch 2 -c`, which continues this folder's last conversation on account 2). Never run that command yourself. \
Chats open on any account can message each other with Claude Code's own ListAgents and SendMessage tools.";

fn tools() -> Value {
    let none = json!({"type": "object", "properties": {}, "additionalProperties": false});
    let read = json!({"readOnlyHint": true, "openWorldHint": false});
    let write = json!({"readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false});
    json!([
        {
            "name": "usage",
            "title": "Usage of every account",
            "description": "Live usage of every Claude account registered in cch: % used of the 5-hour and 7-day windows, \
                when each resets, login status, the default account and the one this chat runs on. \
                Takes a few seconds; spends no tokens.",
            "inputSchema": none, "annotations": read,
        },
        {
            "name": "best_account",
            "title": "Best account to use now",
            "description": "The account `cch auto` would open now, why, and the command that continues this conversation on it. \
                Only recommends: it changes nothing. Takes a few seconds; spends no tokens.",
            "inputSchema": none, "annotations": read,
        },
        {
            "name": "mcp_servers",
            "title": "MCP servers per account",
            "description": "Which MCP servers each account has (names and folders only, no configuration or secrets).",
            "inputSchema": none, "annotations": read,
        },
        {
            "name": "doctor",
            "title": "Check the cch setup",
            "description": "Checks claude, the default account, logins, shared links and MCP servers. \
                Only reports; the `sync` tool repairs what is out of sync.",
            "inputSchema": none, "annotations": read,
        },
        {
            "name": "sync",
            "title": "Sync every account",
            "description": "Shares settings, plugins, folder trust and MCP servers with every account now. \
                Chats already open pick up new MCP servers when restarted.",
            "inputSchema": none, "annotations": write,
        },
        {
            "name": "set_default_account",
            "title": "Set the default account",
            "description": "Sets the account a plain `cch -c` opens. Does not change the account of this chat. \
                Use only when the user asks for it.",
            "inputSchema": {
                "type": "object",
                "properties": {"account": {"type": "string", "description": "Account number or name, e.g. \"2\" or \"work\""}},
                "required": ["account"],
                "additionalProperties": false,
            },
            "annotations": write,
        },
    ])
}

/* ---------------- tools ---------------- */

type ToolResult = Result<String, String>;

/// Runs a cch command (this same binary) and returns its output.
fn cch(args: &[&str]) -> (bool, String) {
    let out = env::current_exe().and_then(|exe| Command::new(exe).args(args).env("NO_COLOR", "1").stdin(Stdio::null()).output());
    match out {
        Ok(o) => {
            let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            (o.status.success(), text.trim().to_string())
        }
        // e.g. the binary was replaced by an upgrade while the chat was open
        Err(e) => (false, format!("could not run cch: {e} (restart the chat if cch was just upgraded)")),
    }
}

fn cch_ok(args: &[&str]) -> ToolResult {
    let (ok, text) = cch(args);
    if ok { Ok(text) } else { Err(text) }
}

fn registered() -> Result<Accounts, String> {
    let accounts = load();
    if accounts.is_empty() { Err("no accounts registered (the user runs: cch add 1)".into()) } else { Ok(accounts) }
}

/// The account this chat runs on: the one whose dir is claude's config dir.
fn current_account(accounts: &Accounts) -> Option<u32> {
    let dir = PathBuf::from(env::var_os("CLAUDE_CONFIG_DIR")?);
    accounts.iter().find(|(_, a)| same_dir(&a.dir, &dir)).map(|(&n, _)| n)
}

fn window_json((used, reset): Window) -> Value {
    json!({"used_percent": used.round(), "resets_in": reset.map(until)})
}

fn read_usage(accounts: &Accounts) -> Vec<(u32, Usage)> {
    let results = query_all(accounts);
    cache_update(&results.iter().filter_map(|(n, r)| Some((*n, r.clone().ok()?))).collect::<Vec<_>>());
    results
}

fn pretty(v: &Value) -> ToolResult {
    serde_json::to_string_pretty(v).map_err(|e| e.to_string())
}

fn usage_json(accounts: &Accounts, results: &[(u32, Usage)], default: Option<u32>, current: Option<u32>) -> Value {
    let list: Vec<Value> = accounts
        .iter()
        .map(|(&n, a)| {
            let mut o = json!({"account": n, "name": a.name, "default": default == Some(n), "this_chat": current == Some(n)});
            if a.api {
                o["billing"] = json!("API key, pay per token: no 5-hour or 7-day limits");
                return o;
            }
            o["email"] = json!(email(&a.dir));
            match results.iter().find(|(m, _)| *m == n).map(|(_, r)| r) {
                Some(Ok((h5, d7))) => {
                    o["five_hour"] = window_json(*h5);
                    o["seven_day"] = window_json(*d7);
                }
                Some(Err(e)) => o["error"] = json!(e),
                None => o["error"] = json!("failed"),
            }
            o
        })
        .collect();
    json!({"accounts": list})
}

fn best_json(accounts: &Accounts, p: &Pick, current: Option<u32>) -> Value {
    let reason = match p.why {
        Why::Expiring => format!("its 7-day quota expires first and ~{}% would go unused", p.waste.round()),
        Why::Room => "it has the most room".into(),
        Why::Tight => "every account is nearly full; this one has the most left".into(),
    };
    let here = current == Some(p.n);
    json!({
        "account": p.n,
        "name": accounts.get(&p.n).and_then(|a| a.name.as_deref()),
        "reason": reason,
        "five_hour": window_json((p.h5, p.t5)),
        "seven_day": window_json((p.d7, p.t7)),
        "this_chat": here,
        "to_switch": if here {
            "nothing to do: this chat already runs on it".to_string()
        } else {
            format!("exit this chat, then run: cch {} -c", p.n)
        },
    })
}

/// None: no such tool.
fn call(name: &str, args: &Value) -> Option<ToolResult> {
    Some(match name {
        "usage" => registered().and_then(|a| pretty(&usage_json(&a, &read_usage(&a), default_account(), current_account(&a)))),
        "best_account" => registered().and_then(|a| match pick_auto(&read_usage(&a), now_ms()) {
            Some(p) => pretty(&best_json(&a, &p, current_account(&a))),
            None => Err("no account has room left, or none could be read (see the usage tool)".into()),
        }),
        "mcp_servers" => cch_ok(&["mcp"]),
        // it exits with an error when it finds problems, but the report is the answer
        "doctor" => Ok(cch(&["doctor"]).1),
        "sync" => cch_ok(&["sync"]),
        "set_default_account" => match &args["account"] {
            Value::String(s) => cch_ok(&["use", s]),
            Value::Number(n) => cch_ok(&["use", &n.to_string()]),
            _ => Err("missing \"account\": a number or name".into()),
        },
        _ => return None,
    })
}

/* ---------------- protocol ---------------- */

fn error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The answer to one message; None for notifications and responses, which get none.
fn handle(m: &Value) -> Option<Value> {
    if !m.is_object() {
        return Some(error(Value::Null, -32600, "invalid request"));
    }
    let id = m.get("id")?.clone();
    let method = m["method"].as_str()?;
    let params = &m["params"];
    let result = match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            json!({
                "protocolVersion": PROTOCOLS.iter().find(|p| **p == asked).unwrap_or(&PROTOCOLS[0]),
                "capabilities": {"tools": {}},
                "serverInfo": {"name": NAME, "title": "cch: Claude accounts", "version": VERSION},
                "instructions": INSTRUCTIONS,
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            match call(name, &params["arguments"]) {
                Some(r) => {
                    let failed = r.is_err();
                    json!({"content": [{"type": "text", "text": r.unwrap_or_else(|e| e)}], "isError": failed})
                }
                None => return Some(error(id, -32602, &format!("unknown tool \"{name}\""))),
            }
        }
        _ => return Some(error(id, -32601, &format!("method \"{method}\" not found"))),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

/// Answers one message at a time until the client closes stdin.
pub fn serve() -> ExitCode {
    if io::stdin().is_terminal() {
        eprintln!("cch: MCP server waiting for a client on stdin (add it to Claude Code with `cch mcp install`; Ctrl+C quits)");
    }
    let mut out = io::stdout();
    for line in io::stdin().lock().split(b'\n') {
        let Ok(line) = line else { break };
        if line.trim_ascii().is_empty() {
            continue;
        }
        let reply = match serde_json::from_slice::<Value>(&line) {
            Ok(m) => handle(&m),
            Err(_) => Some(error(Value::Null, -32700, "parse error")),
        };
        if let Some(r) = reply
            && writeln!(out, "{r}").and_then(|_| out.flush()).is_err() {
                break;
            }
    }
    ExitCode::SUCCESS
}

/* ---------------- cch mcp install / uninstall ---------------- */

/// Adds the server to (or removes it from) the Claude dir in use and every account.
pub fn install(on: bool) -> ExitCode {
    let accounts = load();
    let base = claude_dir();
    let file = claude_json(&base);
    // before: settles servers added or removed in an account, which would undo this change
    let before = sync_all(&accounts, &base);
    let mut v = match fs::read(&file) {
        Ok(b) => match serde_json::from_slice::<Value>(&b) {
            Ok(v) if v.is_object() => v,
            _ => return erro(&format!("{} is not valid JSON; not touching it", file.display())),
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => json!({}),
        Err(e) => return erro(&format!("could not read {}: {e}", file.display())),
    };
    if !on && mcp_get(&v, NAME).is_none() {
        println!("the cch MCP server is not installed");
        return ExitCode::SUCCESS;
    }
    // "cch" and not this binary's path, which changes on upgrades (Homebrew)
    mcp_set(&mut v, NAME, on.then(|| json!({"type": "stdio", "command": "cch", "args": ["mcp", "serve"], "env": {}})));
    if let Err(e) = write_claude_json(&file, &v) {
        return erro(&format!("could not write {}: {e}", file.display()));
    }
    let failed: Vec<_> = before.into_iter().chain(sync_all(&accounts, &base)).filter_map(|(n, r)| Some((n, r.err()?))).collect();
    for (n, e) in &failed {
        eprintln!("cch: account {}: {e}", label(&accounts, *n));
    }
    if on {
        println!("cch MCP server added to {} and {} account(s)", base.display(), accounts.len());
        println!("restart open chats to use it, then ask Claude: \"which account has the most room?\"");
    } else {
        println!("cch MCP server removed (chats already open keep it until restarted)");
    }
    if failed.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(method: &str, params: Value) -> Value {
        handle(&json!({"jsonrpc": "2.0", "id": 7, "method": method, "params": params})).unwrap()
    }

    #[test]
    fn handshake() {
        let r = ask("initialize", json!({"protocolVersion": "2025-06-18"}));
        assert_eq!(r["id"], 7);
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(ask("initialize", json!({"protocolVersion": "1999-01-01"}))["result"]["protocolVersion"], PROTOCOLS[0]);
        assert_eq!(ask("ping", Value::Null)["result"], json!({}));
        assert!(handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).is_none());
    }

    #[test]
    fn protocol_errors() {
        assert_eq!(ask("nope", Value::Null)["error"]["code"], -32601);
        assert_eq!(ask("tools/call", json!({"name": "nope"}))["error"]["code"], -32602);
        assert_eq!(handle(&json!([])).unwrap()["error"]["code"], -32600);
        // a tool that fails is a result the model can read, not a protocol error
        let r = ask("tools/call", json!({"name": "set_default_account", "arguments": {}}));
        assert_eq!(r["result"]["isError"], true);
    }

    #[test]
    fn tool_list() {
        let r = ask("tools/list", Value::Null);
        let list = r["result"]["tools"].as_array().unwrap();
        assert_eq!(list.len(), 6);
        assert!(list.iter().all(|t| t["inputSchema"]["type"] == "object" && t["description"].is_string()));
    }

    #[test]
    fn account_reports() {
        let a = parse_registry(&json!({"1": {"dir": "/a", "name": "work"}, "2": {"dir": "/b"}, "3": {"dir": "/c", "api": true}}));
        let results = vec![(1, Ok(((40.4, None), (10.0, None)))), (2, Err("timed out".to_string()))];
        let u = usage_json(&a, &results, Some(1), Some(2));
        assert_eq!(u["accounts"][0]["five_hour"]["used_percent"], 40.0);
        assert_eq!(u["accounts"][0]["default"], true);
        assert_eq!(u["accounts"][1]["error"], "timed out");
        assert_eq!(u["accounts"][1]["this_chat"], true);
        assert!(u["accounts"][2].get("error").is_none());
        let p = pick_auto(&results, 0).unwrap();
        assert_eq!(best_json(&a, &p, Some(2))["to_switch"], "exit this chat, then run: cch 1 -c");
        assert_eq!(best_json(&a, &p, Some(1))["this_chat"], true);
    }
}
