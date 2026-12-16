<p align="center">
  <img src="https://github.com/user-attachments/assets/f522aea5-bddb-4079-8379-e565380ab492" alt="owlbuster" width="400"/>
</p>

# owlbuster

Fast directory/DNS/vhost fuzzer in Rust — gobuster compatible with owl-style output.

## Features

- **4 modes**: `dir` (HTTP), `dns` (subdomains), `vhost` (Host header), `fuzz` (FUZZ marker)
- **No auto-redirects** — shows `Location` header as ` -> <url>`
- **Real scanned counter** — tracks actual HTTP requests via atomic counter
- **Colorized output** — status codes (green/yellow/red/magenta), URLs (blue), redirects (cyan)
- **Clean URLs** — strips `:443`/`:80`
- **Progress bar** — on stderr, shows `scanned | found | errors`
- **Auto-update** — checks GitHub releases on every run, installs with `--up`
- **Formats**: txt (owl), JSON, CSV

## Installation

```bash
# From source
git clone https://github.com/ex6p/owlbuster
cd owlbuster
cargo build --release
cp target/release/owlbuster ~/.cargo/bin/

# Or download release binary from GitHub
```

## Usage

```bash
# Directory enumeration
owlbuster dir -u https://target.com -w wordlist.txt -t 50 -s 200,301,403

# Subdomain enumeration
owlbuster dns -d example.com -w subdomains.txt -t 100 -Q all

# Virtual host enumeration
owlbuster vhost -u https://target.com -w subdomains.txt -t 50

# Fuzzing (replace FUZZ marker)
owlbuster fuzz -u https://target.com/FUZZ -w wordlist.txt -t 50

# Auto-update
owlbuster update --check
owlbuster update --install
```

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

## Flags

| Flag | Description |
|------|-------------|
| `-u, --url` | Target URL (required) |
| `-w, --wordlist` | Wordlist file (required) |
| `-t, --threads` | Threads (default: 50) |
| `-s, --status-codes` | Status codes to show (default: 200,204,301,302,307,403) |
| `--blacklist` | Status codes to hide |
| `-e, --extensions` | Extensions (php,html,txt) — dir only |
| `--fuzz-marker` | Marker to replace — fuzz only |
| `-Q` | DNS query type: a, aaaa, cname, all |
| `-f, --format` | Output: txt, json, csv |
| `-o, --output` | Output file |
| `-v, --verbose` | Show all results |
| `-q, --quiet` | Only show found |
| `-i, --insecure` | Skip TLS verify |
| `--timeout` | Request timeout (default: 10s) |
| `--up` | Check and install update |

## Update

```bash
# Check only
owlbuster update --check

# Install if available
owlbuster update --install

# Auto-check runs on every command — shows warning if outdated
```

## Build

```bash
cargo build --release
# Binary at target/release/owlbuster (~5MB)
```

## License

MIT