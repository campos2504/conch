<p align="center">
  <img src="assets/cch.png" width="336" alt="cch mascot: a pixel-art hermit crab next to its spiral conch, which has big eyes and a smile">
</p>

<h1 align="center">cch</h1>

<p align="center">
  <strong>Same shell, another crab.</strong><br>
  Switch Claude Code accounts without logging in again, and keep the same conversation.
</p>

<p align="center">
  <a href="https://github.com/campos2504/conch/releases/latest"><img src="https://img.shields.io/github/v/release/campos2504/conch?color=d97757" alt="Latest release"></a>
  <a href="https://github.com/campos2504/conch/actions/workflows/ci.yml"><img src="https://github.com/campos2504/conch/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/campos2504/conch" alt="MIT license"></a>
</p>

---

`cch` (short for **c**on**ch**) is a small command-line tool for people who use Claude Code with more than one subscription account. When one account hits its 5-hour or 7-day limit, you can continue the same conversation on another account with a single command, without `/logout`, `/login`, or starting over.

```sh
cch 2 -c    # continue this folder's last conversation, now on account 2
```

The conversation is the shell and stays put. The account is the crab that moves in to carry it.

## Features

- **One-command switching.** `cch 2` opens Claude Code on account 2; `cch 2 -c` continues where you left off.
- **Shared history.** Every account sees the same conversations, so `-c`, `--resume` and `/resume` work across accounts.
- **Chats that talk to each other.** An open chat can send a request to another one, even on a different account. See [Messages between chats](#messages-between-chats).
- **No login interruptions.** Each chat refreshes its own login, safely alongside other chats on the same account.
- **Usage overview.** `cch` shows the 5-hour and 7-day usage, reset times and login status of all accounts. Reading usage costs no tokens.
- **Your setup follows you.** Settings, `CLAUDE.md`, skills, agents, commands, plugins, mods in development, folder trust and MCP servers are the same on every account.
- **API-key accounts.** Besides subscriptions, register a pay-per-token account with `cch add 3 --api`. The key is kept in the macOS Keychain, never on the command line.
- **Ask Claude about your accounts.** `cch mcp install` adds an MCP server, so you can ask "which account has the most room?" inside a chat. See [MCP server](#mcp-server).
- **Aliases and a default account.** Refer to accounts by number or by name (`cch work`), and set a default with `cch use`.
- **Shell completions** for fish, bash and zsh, including account names and current usage.
- **Small, dependency-free binary**, written in Rust.

## Requirements

- [Claude Code](https://claude.com/claude-code) installed, with `claude` on your `PATH`.
- Linux (x86_64 or arm64) or macOS (Intel or Apple Silicon). See [Platform support](#platform-support).
- Linux (x86_64 or arm64). See [Platform support](#platform-support) for macOS and Windows.

## Installation

### Homebrew (Linux and macOS)

```sh
brew install campos2504/tap/cch
```

Completions for bash, zsh and fish are installed automatically. Upgrade with `brew upgrade cch`.

### Install script

```sh
curl -fsSL https://raw.githubusercontent.com/campos2504/conch/main/install.sh | sh
```

The script:

1. Downloads the prebuilt binary for your platform from the [latest release](https://github.com/campos2504/conch/releases/latest).
2. Installs it into `~/.local/bin`.
3. Installs shell completions for fish, bash and zsh.

If no prebuilt binary matches your platform, it builds from source with `cargo`.

To install somewhere else, set `CCH_INSTALL_DIR`:

```sh
curl -fsSL https://raw.githubusercontent.com/campos2504/conch/main/install.sh | CCH_INSTALL_DIR=/usr/local/bin sh
```

Make sure the install directory is on your `PATH`. The installer prints a warning if it is not.

### Prebuilt binaries

Download the archive for your platform from the [releases page](https://github.com/campos2504/conch/releases/latest), extract it, and move `cch` to a directory on your `PATH`.

### From source

Requires a recent stable Rust toolchain.

```sh
git clone https://github.com/campos2504/conch
cd conch
./install.sh --from-source     # or: cargo install --path .
```

### Verify the installation

```sh
cch --version
```

### Upgrade

```sh
cch upgrade
```

This checks the latest release and, if it is newer, reinstalls into the same directory. If you installed with Homebrew, use `brew upgrade cch` instead.

### Uninstall

With Homebrew: `brew uninstall cch`. Otherwise:

```sh
rm ~/.local/bin/cch
rm -f ~/.config/fish/completions/cch.fish \
      ~/.local/share/bash-completion/completions/cch \
      ~/.zfunc/_cch
rm -rf ~/.config/cch ~/.cache/cch     # account registry and usage cache
rm -rf ~/.local/share/cch             # account logins created by `cch add`
```

Your conversations live in your Claude config dir and are not affected.

## Getting started

**1. Register your accounts.** Each account gets a number and, optionally, a name. `cch add` opens the Claude login in your browser once:

```sh
cch add 1 --name personal
cch add 2 --name work
```

**2. Check usage across all accounts:**

```sh
cch
```

```
   no  name      account                 5 hours           7 days        login
 *  1  personal  me@example.com          ▰▰▰▰▱  83%  1h12  ▰▰▱▱▱  41%  4d2h  ok, 6h40
    2  work      me@work.example.com     ▱▱▱▱▱   2%  4h51  ▰▱▱▱▱  12%  6d1h  ok, 7h58
```

**3. Switch accounts and keep the conversation.** Exit the current chat, then:

```sh
cch 2 -c        # or: cch work -c
```

**4. Optionally, add an API-key account.** It is billed per token instead of using a subscription, so it has no 5-hour or 7-day limits and `cch auto` never picks it. The key is asked with the input hidden (or read from stdin) and stored in the macOS Keychain (on Linux, a `0600` file in the account directory):

```sh
cch add 3 --api --name api
cch 3 -c        # continue the conversation, now billed to the API key
```

**5. Optionally, set a default account** so a plain `cch -c` uses it:

```sh
cch use 2
```

## Usage

```
cch [ACCOUNT] [CLAUDE OPTIONS]
cch <COMMAND> [ARGS]
```

`ACCOUNT` is an account number or name. Any other options are passed straight to `claude`, so everything Claude Code accepts works: `-c`, `--resume <id>`, `--model <name>`, and so on.

Pick the model up front with a word or a short flag (first and last letter); it becomes `--model ALIAS`, so Claude Code uses the latest version of that model:

| word | flag | model |
|---|---|---|
| `opus` | `-os` | Opus |
| `sonnet` | `-st` | Sonnet |
| `haiku` | `-hu` | Haiku |
| `fable` | `-fe` | Fable |

```
cch opus -c          # default account, Opus, continue the last conversation
cch 3 -st            # account 3, Sonnet
cch work -hu -m "hi" # account "work", Haiku, sending a message
```

### Opening a chat

| Command | Description |
| --- | --- |
| `cch 2` | Open Claude Code on account 2 |
| `cch work` | Open Claude Code on the account named `work` |
| `cch 2 -c` | Continue this folder's last conversation on account 2 |
| `cch 2 --resume` | Pick a conversation to resume on account 2 |
| `cch 2 -m "text"` | Open the chat and send a first message (`-m`, `--message`) |
| `cch 2 opus` / `cch 2 -os` | Open account 2 on the latest Opus (also `sonnet`/`-st`, `haiku`/`-hu`, `fable`/`-fe`) |
| `cch -c` | Same as above, on the default account |
| `cch auto [MODEL] [options]` | Open on the best account. It needs 25% free in the 5-hour window, so the chat does not stop halfway (a 5h window about to reset counts as refilling), and 10% in the 7-day one. An account whose 7-day window resets within 48h and, at the pace it is being used, would reset with quota left over goes first, earliest reset first. Otherwise the one with the most room in its fuller window, and among equals the one furthest behind its pace. `cch auto -os -c` continues the conversation on Opus |

### Managing accounts

| Command | Description |
| --- | --- |
| `cch add N [-n NAME] [DIR]` | Register account `N` and log in once. `DIR` defaults to `~/.local/share/cch/accounts/N` (`-n`, `--name`) |
| `cch add N --api [-n NAME] [DIR]` | Register an API-key account. Asks for the key (`sk-ant-…`) with the input hidden, or reads it from stdin: `cch add 3 --api < key.txt` |
| `cch login N` | Log in to account `N` again (for an API account: asks for the key again) |
| `cch desktop N` | Open the Claude Desktop app (macOS) on account `N`, in its own profile and window. Log in there once; the desktop login is separate from Claude Code's |
| `cch desktop ls` | List desktop profiles: the e-mail logged in to each, the account's Claude Code login, and which windows are open |
| `cch desktop add N` | Create account `N`'s desktop profile and open it to log in |
| `cch desktop rm N [-y]` | Delete account `N`'s desktop profile (asks first; `-y` skips the question). The Claude Code login is not touched |
| `cch name N NAME` | Set a name for account `N` (`cch name N -` removes it) |
| `cch use N` | Set the default account for the current Claude config dir |
| `cch unset` | Clear the default account; `claude` then uses its own login |
| `cch remove N` | Unregister account `N` (its directory is kept; the API key of an API account is deleted) |

### Information and maintenance

| Command | Description |
| --- | --- |
| `cch`, `cch usage` | Usage of all accounts (`--usage`). The default account is marked `*` |
| `cch usage --watch` | Refresh the usage table every 60 seconds (`-w`) |
| `cch mcp` | MCP servers and which accounts (and the Claude dir in use) have them |
| `cch mcp install` | Add cch's own [MCP server](#mcp-server) to Claude Code on every account; `cch mcp uninstall` removes it |
| `cch sync` | Share settings, plugins and MCP servers with every account now, instead of when each one is opened |
| `cch doctor` | Check `claude`, the default account, logins, shared links and MCP servers; `--fix` repairs what syncing can |
| `cch roll` | Watch the conch roll across the terminal. Just for fun; plain `cch` also plays the conch worrying as its crab leaves and smiling when a new one moves in |
| `cch mod install` | Add the cch mod to Claude Code: the shell (account) and its 5h/7d usage above the prompt, a warning when it gets tight, and `/conch`. Run it again after upgrading cch; `cch mod uninstall` removes it |
| `cch completion SHELL` | Print the completion script for `fish`, `bash` or `zsh` |
| `cch version` | Print the version (`-v`, `--version`) |
| `cch upgrade` | Upgrade to the latest release (`-u`, `--upgrade`) |
| `cch help` | Show help (`-h`, `--help`) |

### Messages between chats

Chats opened with `cch` can message each other, whatever account each one runs on. Just ask Claude:

```
which other sessions are open?
ask the session "api" to run the tests and tell you the result
```

Name a chat when opening it, so it is easy to refer to: `cch 2 --name api` (or `/rename api` inside it).

This is Claude Code's own messaging between sessions; `cch` only shares the list of open chats between accounts. The chat that receives a message acts within its own permissions, never treats the message as your approval, and spends its own account's usage. A message to a chat in a different permission mode may be held there until you accept it.

After upgrading from a version without this, run `cch sync` once to include the chats already open.

### MCP server

`cch mcp install` adds cch as an MCP server to your Claude config dir and every account. Restart open chats, then ask Claude things like "how much of my limits is left?" or "which account should I use now?".

| Tool | What it does |
| --- | --- |
| `usage` | 5-hour and 7-day usage, reset times and e-mail of every account, and which one the chat runs on |
| `best_account` | The account `cch auto` would open, why, and the command to continue the conversation on it |
| `mcp_servers` | Which accounts have which MCP servers |
| `doctor` | The `cch doctor` report (never repairs) |
| `sync` | Same as `cch sync` |
| `set_default_account` | Same as `cch use N` |

Reading usage spends no tokens of the limits, but tool results, including account e-mails, become part of the conversation. Claude cannot move a running chat to another account: it gives you the command to run after exiting. Adding, removing and logging in to accounts stay in the terminal.

For other MCP clients, such as Claude Desktop, configure a stdio server with the full path of `cch` (see `which cch`):

```json
{ "mcpServers": { "cch": { "command": "/opt/homebrew/bin/cch", "args": ["mcp", "serve"] } } }
```

### Shell completions

The install script sets these up. To install them manually:

```sh
cch completion fish > ~/.config/fish/completions/cch.fish
cch completion bash > ~/.local/share/bash-completion/completions/cch
cch completion zsh  > ~/.zfunc/_cch    # requires: fpath+=~/.zfunc; autoload -U compinit && compinit
```

### Environment variables

| Variable | Description |
| --- | --- |
| `CLAUDE_CONFIG_DIR` | The Claude config dir whose conversations are used (default `~/.claude`) |
| `CCH_INSTALL_DIR` | Install directory for `install.sh` and `cch upgrade` (default `~/.local/bin`) |
| `CCH_CLAUDE` | Path to the `claude` executable (default `claude`) |
| `NO_COLOR` | Disable colors and animations |

Colors and animations are only used on an interactive terminal, so output piped to other programs stays plain.

## How it works

Each account is a Claude config dir with its own login. When you run `cch 2`:

1. **The conversation is shared.** In the account's directory, `cch` replaces the conversation entries (`projects/`, `history.jsonl`, `file-history/`, `todos/`, `plans/`, ...), the list of open chats (`sessions/`) and your own settings and extensions (`settings.json`, `CLAUDE.md`, `skills/`, `agents/`, `commands/`, `plugins/`, `dev-mods/`) with links to your Claude config dir. Anything that was already there is kept as `<name>.cch-bak`.
2. **Your per-folder settings are copied.** Folder trust, approved tools and MCP servers from `.claude.json` are merged into the account. MCP servers go both ways: one added (or removed) while using any account reaches the others the next time cch opens them, so `cch 4 -c` keeps the MCP servers you set up on account 3. The account's own login data is never touched.
3. **Claude Code runs with the account's directory.** `claude` starts with `CLAUDE_CONFIG_DIR` set to the account dir, so it refreshes the login by itself and coordinates with any other process using the same account.

Nothing is written to your shell environment, and `cch` never stores or transmits your tokens.

**Why not pass the account's token to `claude` directly?** Refreshing an OAuth login revokes the previous access token immediately. A `claude` started with a fixed token cannot pick up the new one, so any refresh of that account, by another chat or another tool, would interrupt the conversation with a login prompt.

Usage is read through the Claude Code control protocol (`get_usage`), which costs no tokens.

### Files

| Path | Contents |
| --- | --- |
| `~/.config/cch/accounts.json` | Account registry (numbers, names, directories) |
| `~/.local/share/cch/accounts/N/` | Login of each account created with `cch add` |
| Keychain item `cch-api-key` (account `N`) | API key of an API-key account on macOS; on Linux `.cch-api-key` (mode `0600`) in the account directory |
| `~/.cache/cch/usage.json` | Last usage read, used by shell completions |
| `<claude config dir>/.cch-account` | Default account for that Claude config dir |

## Platform support

| Platform | Status |
| --- | --- |
| Linux (x86_64, arm64) | Supported |
| macOS (Intel, Apple Silicon) | Supported. Claude Code keeps logins in the macOS Keychain and `cch` reads them from there |
| Windows | Not supported |

## Limitations

- Switching accounts happens between chats: exit the current chat, then run `cch N -c`. A running chat cannot change accounts.
- An account shares its conversations with the Claude config dir `cch` was last run from. Using the same account from two different Claude config dirs at the same time sends both conversations to the most recent one.
- An API-key account has no 5-hour or 7-day usage to show: `cch` lists it as pay per token, and `cch auto` skips it so it never spends money on its own.
- `Ctrl+C` is handled by `claude`; `cch` does not intercept it.

## Terms of use

Using several subscription accounts may be subject to Anthropic's terms of service. You are responsible for making sure your use complies with them. This project is not affiliated with, endorsed by, or sponsored by Anthropic.

## License

[MIT](LICENSE)
