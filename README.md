<p align="center">
  <img src="https://github.com/user-attachments/assets/f522aea5-bddb-4079-8379-e565380ab492" alt="owlbuster" width="400"/>
</p>

<p align="center">
  <strong>Fast directory/DNS/vhost fuzzer in Rust</strong> — gobuster compatible with owl-style output
</p>

<p align="center">
  <a href="https://github.com/ex6p/owlbuster/releases"><img src="https://img.shields.io/github/v/release/ex6p/owlbuster?style=flat-square&label=release" alt="Release"></a>
  <a href="https://github.com/ex6p/owlbuster/actions"><img src="https://img.shields.io/github/actions/workflow/status/ex6p/owlbuster/rust.yml?style=flat-square" alt="Build"></a>
  <a href="https://github.com/ex6p/owlbuster/blob/master/LICENSE"><img src="https://img.shields.io/github/license/ex6p/owlbuster?style=flat-square" alt="License"></a>
  <a href="https://rust-lang.org"><img src="https://img.shields.io/badge/rust-1.75+-orange?style=flat-square&logo=rust" alt="Rust"></a>
</p>

---

## Features

| Feature | Description |
|---------|-------------|
| **4 Modes** | `dir` (HTTP), `dns` (subdomains), `vhost` (Host header), `fuzz` (FUZZ marker) |
| **No auto-redirects** | Shows `Location` header as ` -> <url>` — you decide what to follow |
| **Real scanned counter** | Atomic counter tracks actual HTTP requests sent |
| **Colorized output** | Status codes (2xx green, 3xx yellow, 4xx red, 5xx magenta), URLs blue, redirects cyan |
| **Clean URLs** | Strips default ports (`:443`/` :80`) automatically |
| **Progress bar** | On stderr — shows `scanned \| found \| errors` in real-time |
| **Auto-update** | Checks GitHub releases on every run, installs with `--up` |
| **Multiple formats** | txt (owl), JSON, CSV |

---

## Installation

### One-liner (auto-detects OS, installs Rust if needed, downloads prebuilt or builds)

```bash
curl -fsSL https://raw.githubusercontent.com/ex6p/owlbuster/master/install.sh | bash
```

### From Source

```bash
git clone https://github.com/ex6p/owlbuster
cd owlbuster
cargo build --release
cp target/release/owlbuster ~/.cargo/bin/
```

### Pre-built Binaries

Download from [GitHub Releases](https://github.com/ex6p/owlbuster/releases) — Linux x86_64, macOS, Windows.

> **Tip:** Add `~/.cargo/bin` to your PATH if not already:
> ```bash
> export PATH="$HOME/.cargo/bin:$PATH"
> ```

---

## Usage

### Directory Enumeration

```bash
owlbuster dir -u https://target.com -w wordlist.txt -t 50 -s 200,301,403
```

### Subdomain Enumeration

```bash
owlbuster dns -d example.com -w subdomains.txt -t 100 -Q all
```

### Virtual Host Enumeration

```bash
owlbuster vhost -u https://target.com -w subdomains.txt -t 50
```

### Fuzzing (FUZZ Marker Replacement)

```bash
owlbuster fuzz -u https://target.com/FUZZ -w wordlist.txt -t 50
```

### Auto-Update

```bash
owlbuster update --check      # Check only
owlbuster update --install    # Install if available
```

---

## Output Example

```
    ,_,
   (.,.)
   (   ) [github.com/ex6p/owlbuster]
<<-"-"---owlbuster->>
method: get
protocol: https
filter: 200,301,403
wordlist: common.txt [4754 words]
mode: dir
threads: 50
<<-----start------->>
starting owlbuster 1.0...
/admin                                    [301] --[size: 274]--[https://target.com/admin] -> https://target.com/admin/
/.bash_history                            [406] --[size: 226]--[https://target.com/.bash_history]
/index.html                               [200] --[size: 981]--[https://target.com/index.html]
<<------end-------->>
found: 3  scanned: 4754  time: 12.3s  errors: 0
```

---

## Flags Reference

### Global Flags

| Flag | Short | Description | Default |
|------|-------|-------------|---------|
| `--url` | `-u` | Target URL (required) | — |
| `--wordlist` | `-w` | Wordlist file (required) | — |
| `--threads` | `-t` | Concurrent threads | `50` (`100` for DNS) |
| `--status-codes` | `-s` | Status codes to show | `200,204,301,302,307,403` |
| `--blacklist` | | Status codes to hide | — |
| `--format` | `-f` | Output format: `txt`, `json`, `csv` | `txt` |
| `--output` | `-o` | Output file | stdout |
| `--verbose` | `-v` | Show all responses (including filtered) | false |
| `--quiet` | `-q` | Only show found results | false |
| `--insecure` | `-i` | Skip TLS certificate verification | false |
| `--timeout` | | Request timeout | `10s` |
| `--update` | `--up` | Check and install update | false |

### Mode-Specific Flags

| Mode | Flag | Description |
|------|------|-------------|
| `dir` | `-e, --extensions` | Extensions to append (e.g. `php,html,txt`) |
| `dir` | `-x, --exclude-ext` | Extensions to exclude |
| `dns` | `-Q, --query-type` | Query type: `a`, `aaaa`, `cname`, `all` |
| `dns` | `--wildcard` | Custom wildcard IP to filter |
| `vhost` | `--header` | Custom Host header value |
| `fuzz` | `-m, --fuzz-marker` | Marker to replace (default: `FUZZ`) |

---

## Tips

> **Use `--blacklist` instead of `--status-codes`** to see everything except certain codes (e.g., hide 404/400):
> ```bash
> owlbuster dir -u https://target.com -w wordlist.txt --blacklist 404,400
> ```
>
> **Combine extensions with dir mode** for comprehensive coverage:
> ```bash
> owlbuster dir -u https://target.com -w wordlist.txt -e php,html,txt,js,json,xml
> ```
>
> **Use JSON output for automation**:
> ```bash
> owlbuster dir -u https://target.com -w wordlist.txt -f json -o results.json
> jq '.results[] | select(.status == 200)' results.json
> ```
>
> **DNS mode: use `-Q all` for maximum coverage** — queries A, AAAA, and CNAME in parallel:
> ```bash
> owlbuster dns -d example.com -w subdomains.txt -Q all -t 100
> ```
>
> **Vhost mode: filter by response size** to ignore default pages:
> ```bash
> owlbuster vhost -u https://target.com -w subdomains.txt --blacklist 404 --size 1234
> ```

---

## Notes

> **No auto-redirects by design** — owlbuster shows the `Location` header but doesn't follow it. This prevents infinite loops and lets you analyze redirect chains manually.
>
> **Rate limiting** — high thread counts (`-t 100+`) may trigger WAFs or get you blocked. Start conservative (`-t 20-30`) and increase gradually.
>
> **TLS verification** — `--insecure` / `-i` disables certificate validation. Only use against targets you own or have explicit permission to test.
>
> **Auto-update runs on every command** — a one-line warning appears if a newer version exists. Use `--up` to install immediately.
>
> **HTTP/1.1 only** — forces HTTP/1.1 (`http1_only()`) for nginx compatibility. HTTP/2 is not supported.
>
> **Progress bar on stderr** — pipe stdout to a file while keeping progress visible:
> ```bash
> owlbuster dir -u https://target.com -w wordlist.txt -o results.txt 2>&1 | tee progress.log
> ```

---

## Build from Source

```bash
cargo build --release
# Binary at target/release/owlbuster (~5MB static)
```

### Requirements
- Rust 1.75+
- `cargo` (included with Rust)

---

## License

MIT License — see [LICENSE](LICENSE) for details.

---

<p align="center">
  Made by <a href="https://github.com/ex6p">ex6p</a>
</p>
