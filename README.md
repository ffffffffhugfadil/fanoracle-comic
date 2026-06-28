# FanOracle Comic — Casper Smart Contract

Odra/Rust smart contract for the FanOracle comic book collection tracker, deployed on Casper Network testnet.

## Deployed Contract

| Field | Value |
|---|---|
| Contract Hash | `contract-24ca090961cafb32c6cb39bd6034d175c8e47002e1e32c20e8cf54ca9abb8d40` |
| Package Hash | `contract-package-279e6175282d814b28c02157feacea538a6d3ba4c76bb1b21b4c110d57e92d8a` |
| Network | `casper-test` |

## Entry Points

| Function | Description |
|---|---|
| `init()` | Initialize contract |
| `add_comic(title, issue, grade_x10, is_key, value_cents)` | Add comic to collection |
| `get_count()` | Total comics on chain |
| `get_comic_title(id)` | Get title by ID |
| `get_comic_issue(id)` | Get issue number by ID |
| `get_comic_grade(id)` | Get grade (x10) by ID |
| `get_comic_is_key(id)` | Check if key issue |
| `get_comic_value(id)` | Get value in cents |

## Build

```bash
rustup target add wasm32-unknown-unknown
cargo odra build
```

## MCP Server

## 🌐 Live Demo

https://fanoracle.vercel.app

See [fanoracle-mcp](https://github.com/ffffffffhugfadil/fanoracle-mcp) for the AI tools that interact with this contract.
