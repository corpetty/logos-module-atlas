# Monero wallet stack

**Pinned at:** Basecamp 0.3.2 (`f2fae63`); monero_node_module 0.2.0 (`179c0a8`), monero_wallet_backend 0.2.0 (`34f2c86`), monero_wallet_cli 0.2.0 (`f1ea8a4`), monero_wallet_core_module 0.2.0 (`590f065`), monero_wallet_ui 0.2.0 (`c90c102`), monerod_module 0.2.0 (`b921a3f`), monerod_ui 0.2.0 (`1068ae8`).

Seven catalog packages (none bundled in Basecamp 0.3.2), all `0.2.0`, all published 2026-11-28
(0.1.1 was published 2026-10-07, 0.1.0 2026-09-28..30). 0.2.0 is the **Tor release**: one
per-network setting, **"Use Tor for"** (`all`, `identifying`, `none`), decides which connections go
through Tor, by default the shared Tor that comes with Logos (`tor_module`, Arti, a catalog package
covered in [`platform.md`](platform.md#shared-tor-tor_module-and-tor_ui)), which
`monero_node_module` now **requires**. The default, `identifying`, catches up from a direct node and
then moves the wallet onto an onion node; sends wait until it has. With your own node, payments can
go out through a public onion node instead (`set_local_sends`), and monerod_module's new `txProxy`
sends the local node's own transactions to Tor peers only. Mainnet's seeded public node is now
picked by health among three operators. Also new: a caller gate in the node module, three new
backend methods (`tor_use`, `set_tor_use`, `set_local_sends`), and Monero v0.18.5.4. **Unchanged:**
the core's contract and its lack of any caller check, the password flow, the backend's roles and
send state machine, and the CLI's contract. Every dependency range moved to `~0.2.0`, so upgrade
all seven together. This doc was written against 0.1.0 and re-read at the 0.1.1 and 0.2.0 commits
(the 0.2.0 diffs on 2026-11-30); the source is the commits in `registry.json`:

| catalog name | repo @ pinned commit |
|---|---|
| `monero_wallet_core_module` | [logos-monero-wallet-core-module@590f065](https://github.com/logos-co/logos-monero-wallet-core-module/tree/590f065f28716ff0a51ca2e0fbfde255b936e890) |
| `monero_wallet_backend` | [logos-monero-wallet-backend@34f2c86](https://github.com/logos-co/logos-monero-wallet-backend/tree/34f2c86decec60d93df230653d2957f8432e74ee) |
| `monero_node_module` | [logos-monero-node-module@179c0a8](https://github.com/logos-co/logos-monero-node-module/tree/179c0a867b532841ce85c76861ba448b9b9eeb63) |
| `monerod_module` | [logos-monerod-module@b921a3f](https://github.com/logos-co/logos-monerod-module/tree/b921a3f9f000db15cdb37209de27f1e15e5a0639) |
| `monerod_ui` | [logos-monerod-ui@1068ae8](https://github.com/logos-co/logos-monerod-ui/tree/1068ae89efbb76a316cdac69cae9b3361fd75bf0) |
| `monero_wallet_ui` | [logos-monero-wallet-ui@c90c102](https://github.com/logos-co/logos-monero-wallet-ui/tree/c90c10293153e33de183d76e1604e8cb86bb892e) |
| `monero_wallet_cli` | [logos-monero-wallet-cli@f1ea8a4](https://github.com/logos-co/logos-monero-wallet-cli/tree/f1ea8a4825a3bd28e15750d5af7739e1205b6a61) |
| (build input) | [logos-monero-nix@f8aa903](https://github.com/logos-co/logos-monero-nix/tree/f8aa90321fdd13170c9ab8c493e90839d14c34b4) (pinned by both monerod_module and wallet core; 0.1.1 had both on `5f7ee44`) |
| (runtime dependency) | `tor_module` 0.2.0, see [`platform.md`](platform.md#shared-tor-tor_module-and-tor_ui) |

## 1. Design in one paragraph

`monero_wallet_core_module` (C++) wraps monero_c, the C ABI of Monero's own `wallet2_api.h`
(monero_c `v0.18.5.3-RC1`'s 21 patches replayed on Monero v0.18.5.4, `85f036b`; 0.1.1 shipped
v0.18.5.3; built from source by logos-monero-nix, LGPL-3.0, dynamically linked),
and is the only process that holds a wallet password, seed or key. It holds **exactly one open
wallet per instance**; every long wallet2 call (open/create/restore/close/rescan/build/commit/
change password) is a **ticket** (`startJob` → `jobStatus` → `jobResult` → `ackJob`) served by
one worker thread, while reads answer directly
([README L8-26](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/README.md#L8-L26)).
`monero_wallet_backend` (Rust) is the coordinator every surface is meant to use: wallet registry,
sync/balance poller turned into events, history normalisation, and a **build → review →
broadcast** send state machine, behind a role gate (custodian / approver)
([README](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/README.md#L3-L33)).
`monero_node_module` (Rust) owns per-network daemon endpoint, "Use Tor for" and Tor proxy policy
(fail-closed: a Tor route never falls back to a direct one) and never runs a node; it reads the
built-in Tor's SOCKS port from `tor_module`. `monerod_module` runs monerod in-process via
`libmonerod_c`. Two surfaces sit on the backend: `monero_wallet_ui` (GUI, holds both roles by
default) and `monero_wallet_cli` (headless relay for `logosctl`). The review step governs
**broadcast, not signing** — the engine signs when it builds the preview.

## 2. Modules

| module | type / interface | role | holds key material? | depends on (metadata.json) |
|---|---|---|---|---|
| `monero_wallet_core_module` | core / universal (C++) | wallet2 engine, tickets, reads, seed/view-key reveal, the move onto Tor | **Yes** — password (transiently), keys in wallet2, wallet files | `monero_node_module ~0.2.0` |
| `monero_wallet_backend` | core / cdylib (Rust) | registry, roles gate, poller → events, send state machine, relays "Use Tor for" | No (passwords pass through as call args, not stored) | `monero_wallet_core_module ~0.2.0`, `monero_node_module ~0.2.0` |
| `monero_node_module` | core / cdylib (Rust) | per-network endpoint, "Use Tor for", sends-via setting, mainnet node pick, monerod JSON-RPC client | No (but stores daemon RPC username/password in plaintext) | `tor_module ~0.2.0`; optional `monerod_module ~0.2.0` |
| `monerod_module` | core / universal (C++) | in-process monerod, per-network config (`txProxy`), start/stop/status/log | No | none (calls `tor_module` by name, undeclared) |
| `monero_wallet_ui` | ui_qml | the wallet GUI; default custodian + approver; provides `monero.wallet.unlock`, `monero.accounts.manage`; uses `monero.node.configure`, `tor.manage` | No (password is a SLOT arg; seed a SLOT return) | backend, core, node, each `~0.2.0` (calls only the backend) |
| `monerod_ui` | ui_qml | local node manager, `txProxy` switch, Restart; provides `monero.node.configure` (handoff) | No | `monerod_module ~0.2.0` |
| `monero_wallet_cli` | core / cdylib (Rust) | headless relay of backend methods for `logosctl`; needs both roles enrolled | No (passwords via `@file`, scrubbed after use) | `monero_wallet_backend ~0.2.0` |

Canonical contracts: `modules/<name>/<name>.lidl`. Note the derived `.lidl` of the three Rust
modules prints `depends []` even though `metadata.json` declares dependencies. Every dependency
entry in `metadata.json` is an object `{"name", "version"}` (since 0.1.1); in 0.2.0 every range is
`~0.2.0`, and Basecamp refuses to load a module against an installed dependency outside its range,
so a 0.2.0 module will not load beside a 0.1.x sibling. Contract changes in 0.2.0: the backend
gained `tor_use`, `set_tor_use`, `set_local_sends` (35 methods); the node module gained `tor_use`,
`set_tor_use`, `set_local_sends`, `set_wallet_open`; monerod_module's `getConfig`/`status` describe
`txProxy`. The core's 19 methods and the CLI's are unchanged apart from the version line, though the
core's `status()` now returns more fields than its contract lists (§5).

## 3. Dependencies and call direction

```mermaid
flowchart LR
  WUI["monero_wallet_ui (ui_qml)"] -->|lp calls| BE["monero_wallet_backend<br/>roles, registry, send SM"]
  CLI["monero_wallet_cli (core)"] -->|lp calls| BE
  X["third-party module<br/>(e.g. muster_module)"] -->|intended path| BE
  X -.->|ungated bypass| CORE
  BE --> CORE["monero_wallet_core_module<br/>wallet2 via monero_c<br/>KEYS + PASSWORD"]
  BE -->|"tor_use / set_tor_use / set_local_sends"| NODE["monero_node_module<br/>endpoint, Use Tor for, proxy policy"]
  CORE -->|"effective_node before init and each commit; set_wallet_open"| NODE
  NODE -->|"status(): SOCKS port"| TOR["tor_module (Arti)<br/>SOCKS 127.0.0.1:9250"]
  NODE -.->|"optional dep: rpcEndpoint/status/getConfig, 1.5 s budget"| MD["monerod_module<br/>libmonerod_c in-process"]
  MD -.->|"status() + status_changed (undeclared)"| TOR
  DUI["monerod_ui (ui_qml)"] --> MD
  WUI -.->|"intent monero.node.configure"| DUI
  WUI -.->|"intent tor.manage"| TUI["tor_ui"]
  CORE ==>|"identifying: catch-up, direct"| REMOTE[("public direct node<br/>https, e.g. Cake Wallet")]
  CORE ==>|"all / after catch-up: via SOCKS"| TOR
  TOR ==> ONION[("onion node<br/>e.g. plowsof")]
  CORE ==>|"local mode: http://127.0.0.1:18081/38081/28081"| MD
  NODE ==>|"health/get_info/etc via reqwest, over Tor on a Tor route"| REMOTE
```

The wallet's own chain traffic is wallet2 → daemon directly (or through Tor's SOCKS port); the node
module only supplies the endpoint and proxy (and does its own health/RPC calls). Local vs remote is
the node config's `mode`; direct vs Tor is "Use Tor for" plus the node's address (§7).

## 4. Trust boundaries

**Who holds secrets.** Password: typed into `monero_wallet_ui` (or a CLI `@file`), passed as a
string argument UI → backend → core, used by wallet2, never stored or cached
([core impl.h L20-22](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/monero_wallet_core_impl.h#L20-L22)).
Unchanged in 0.2.0. Seed/view key leave only via `revealSeed(password)` / `revealViewKey(password)`,
which re-verify the password against the `.keys` file
([wallet_runtime.cpp L1070-1085](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L1070-L1085)).
No method returns the spend key. Wallet files are chmod 0600
([L722-724](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L722-L724))
in a 0700 dir ([impl.cpp L50-56](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/monero_wallet_core_impl.cpp#L50-L56)).
The daemon RPC password lives in plaintext in the node module's `monero_nodes.json`;
`monero_node_module.get_node_config` still returns it unredacted to any caller
([node glue.rs L224-229](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/glue.rs#L224-L229)),
and `effective_node` includes it whenever the dialled URL is the stored one. Only the backend's
`node_config` redacts it to `hasPassword`
([backend glue.rs L728-748](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L728-L748)).
Tor needs no secret: nothing in the Tor path holds a credential.

**Caller identity.** The backend reads the host-pushed caller (`logos_rust_sdk::current_caller()`:
`Unknown | HostAnchor | Module{name} | Derived{parent,leaf} | Operator{name}`) and only a plain
`Module(name)` can hold a role or request a send; the host anchor (shell, `logoscore`/`logosctl`
CLI tokens) is always refused
([glue.rs L182-190](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L182-L190),
[gate.rs L99-132](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/gate.rs#L99-L132)).
`caller_identity()` reports what you authenticated as. **New in 0.2.0:** the node module checks
its caller on three methods (below). The core, monerod and CLI modules still check no caller at all.

**Backend role gate** ([gate.rs L8-17, L99-132](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/gate.rs#L8-L132)):

| gate | methods | default holders |
|---|---|---|
| custodian | `open_wallet`, `create_wallet`, `restore_from_seed`, `restore_from_keys`, `change_password`, `reveal_seed`, `reveal_view_key`, `set_active_network`, `set_node_config`, `set_tor_use`, `set_local_sends` (the last two new in 0.2.0; all three node settings refused while a wallet is open) | `["monero_wallet_ui"]` |
| approver | `confirm_send` | `["monero_wallet_ui"]` |
| either role | `close_wallet` | — |
| any named module | `prepare_send`, `cancel_send` (for **any** request id, not just your own) | — |
| ungated | `configure`, `caller_identity`, `list_networks`, `list_wallets`, `job_status`, `wallet_status`, `balances`, `receive_info`, `create_subaddress`, `set_subaddress_label`, `history`, `address_valid`, `node_health`, `node_config`, `local_node`, `tor_use`, `send_status`, `list_sends`, `format_xmr`, `parse_xmr` | — |

Refusals are the opaque `{"ok":false,"error":"not authorized"}`.

**Node module gate (new in 0.2.0)** ([gate.rs](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/gate.rs#L1-L52),
[glue.rs L248-276](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/glue.rs#L248-L276)):
`set_tor_use` and `set_local_sends` admit only `monero_wallet_backend`; `set_wallet_open` admits only
`monero_wallet_core_module`; everything else stays open, **including `set_node_config`,
`remove_node_config` and `init_defaults`**
([glue.rs L213-222](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/glue.rs#L213-L222)).
A `callers.json` in the node module's instance dir (`{"modules": [...], "allowHost": true}`) admits
more, for tests; absent or malformed, only the defaults. The core reports each open and close with
`set_wallet_open(network, open)`, and while a wallet is open on a network the node module refuses
`set_tor_use`/`set_local_sends` for any network and `set_node_config` for that one
([node.rs L283-289](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L283-L289)).
The first job after the core starts clears every lock, so a lock left by a crashed instance does
not stick.

**`configure` is ungated** — "any caller can name itself custodian. Protecting it is deferred,
not refuted" ([glue.rs L22-30](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L22-L30)).
Still true at 0.2.0. It is TOTAL (a role not named is held by nobody) and in-memory only;
persistent roles come from `roles.json` in the backend's instance dir, read once at load (absent →
defaults; unreadable → both roles empty) ([L493-503](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L493-L503)).

**Receipts.** Core tickets return `{jobId:"jN", receipt:<32 hex>}`; the receipt gates only
`jobStatus/jobResult/ackJob/cancelJob` of that ticket, so a job id seen on the event plane is
useless alone ([wallet_runtime.cpp L332-395](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L332-L395)).
It does **not** gate wallet operations: `commit_transaction` takes only `txHandle`, which is
sequential (`tx1`, `tx2`, …) and not bound to the creating ticket
([L805, L817-863](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L805-L863)).
The backend hides core receipts and exposes its own `bN` job ids and `sN` send ids, both readable
by anyone.

**Inter-module access.** Basecamp's `--access-policy` is **off by default**: any loaded module may
call any other. With `enforce`, a module may call only what its `metadata.json` declares
([Basecamp README L212-258](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/README.md#L212-L258)).
`monerod_module` calls `tor_module` without declaring it; under `enforce` that call would be
refused and it would fall back to `127.0.0.1:9250` (inferred from its README, not run).

**What a malicious (or buggy) loaded module can do today** (default policy, or enforce + it
declares the module it calls). Every item from 0.1.1 still holds, with the 0.2.0 differences noted:
- Via the **core directly**, while any wallet is open: `startJob("create_transaction", …)` then
  `startJob("commit_transaction", {txHandle})` — spend with **no password and no approver**; or
  commit the `txHandle` of a preview the user is still reviewing; `close_wallet`; `rescan`. Still
  true at 0.2.0: the only new refusal is `waiting_for_tor:` while the wallet's route has not reached
  Tor yet, a privacy guard, not an authorization.
- Via the backend: `configure` itself into approver/custodian (and evict the GUI); cancel anyone's
  send; occupy the single send slot; read full history, balances, all subaddresses (a privacy
  leak for a privacy coin); mint subaddresses / relabel them. As custodian it can now also change
  "Use Tor for" (`set_tor_use`) and where payments go (`set_local_sends`).
- Via the node module: `set_node_config` still **bypasses the backend's custodian gate**. 0.2.0 only
  refuses it while a wallet is open on that network, so between sessions a module can point the next
  open at an attacker's daemon, name its own `proxy` (`socks5h://…`, so "over Tor" traffic goes
  through a SOCKS proxy it controls), or mark an internet address `own` with `reachThroughTor:false`
  to get a direct route while "Use Tor for" says otherwise. It cannot change "Use Tor for" itself.
  It can still read the stored RPC password (`get_node_config`).
- Via `monerod_module` (no caller check): `configure(network, {"txProxy": false})` or stop/start the
  node. With `txProxy` off, payments the local node holds for Tor go out over the ordinary network
  from this computer's IP after the next start (monerod README).
- Via `monero_wallet_cli` once enrolled: it is a confused deputy — it relays custodian/approver
  calls for **whoever calls it** (no caller check; [glue.rs L182-280](https://github.com/logos-co/logos-monero-wallet-cli/blob/f1ea8a4825a3bd28e15750d5af7739e1205b6a61/rust-lib/src/glue.rs#L182-L280)).
  It relays no Tor setting.
- Guess the wallet password through `revealSeed`; no attempt limit was found (unverified beyond
  reading `verifyPassword`, unchanged in 0.2.0).
- Tor's SOCKS port takes no authentication, so any program on the machine can use it (by design,
  see [`platform.md`](platform.md#shared-tor-tor_module-and-tor_ui)); only `tor_ui` can turn it off.

So the role gate separates the honest surfaces; it is not a boundary against co-loaded code.

## 5. Flows (backend API unless noted)

All backend methods return a **JSON string** `{ "ok": true, … }` / `{ "ok": false, "error" }`
(`address_valid` returns a bool). Amounts are **decimal strings of atomic units** (1 XMR = 1e12);
`format_xmr` / `parse_xmr` are exact and `parse_xmr` refuses >12 decimals
([model.rs L33-59](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/model.rs#L33-L59)).
Full signatures: [glue.rs trait L21-116](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L21-L116).

**Networks.** `list_networks()` → `{networks:["mainnet","stagenet","testnet","regtest"], active}`.
The backend's active network **defaults to `stagenet`**
([L167](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L167));
`set_active_network(n)` is custodian-only and refused while a wallet is open or a send is in flight.

**Use Tor for** (new in 0.2.0; [node README L22-72](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/README.md#L22-L72),
[core README L27-81](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/README.md#L27-L81)).
`tor_use()` → `{ok, network, torUse: all|identifying|none, torUseChosen, existing, sends?}` for the
active network (ungated); `set_tor_use(mode)` (custodian, refused while a wallet is open:
"Close your open accounts to change this.").
- `all`: wallet2 dials the onion node through Tor from the open.
- `identifying` (default): wallet2 catches up from the direct node (no proxy, untrusted), then once
  synchronized the core pauses, goes offline, and re-inits on the onion node through Tor; it never
  goes back. A catch-up node that delivers no new block for 90 s is abandoned for Tor too.
- `none`: direct; Tor is never started; an onion URL is refused.
- While the built-in Tor is still joining, `effective_node` hands the core `proxy: "tor"` and the
  wallet waits offline (`route: waiting_for_tor`).
- A fresh install is `identifying` with `torUseChosen:false`; an install from before 0.2.0 keeps its
  routing (a saved proxy → `all`, none → `none`) with `existing:true`. The GUI asks once per network.

**Create / restore** (custodian; all start a job and return `{ok, jobId:"bN"}`):
- `create_wallet(name, password, label)` — on the active network; language fixed to English.
- `restore_from_seed('{"name","password","seed":"<25 words>","restoreHeight":<number>,"seedOffset"?,"label"?}')`
- `restore_from_keys('{"name","password","address","viewKey","spendKey"?,"restoreHeight":<number>,"label"?}')` — omit/empty `spendKey` ⇒ view-only.
- `restoreHeight` must be a JSON **number** (`as_u64`; anything else becomes 0 = scan from genesis,
  hours) ([L593-620](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L593-L620)).
- Names may not contain `/` or `..`; create/restore fail if the name exists. A created/restored
  wallet is left **open**.

**Open / close.** `open_wallet(name, password)` (custodian) → job. The registry refuses a wallet
known to belong to another network; the core then checks wallet2's nettype after decrypting
([wallet_runtime.cpp L654-661](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L654-L661)).
Refused with "a wallet is already open; close it first" if any wallet is open. On a seeded mainnet
record the node module checks the public node it is about to hand out first (up to 14 s, §7), so an
open can take that much longer. `close_wallet()` (either role) → job; stores, closes, drops pending
transactions, and unlocks the node settings. `job_status("bN")` → `{ok, jobId, kind, state:
queued|running|done|failed, result?, error?}`; open-like results are `{name, network, address,
watchOnly}`. `list_wallets()` → `{wallets:[{name, network, label, viewOnly, restoreHeight,
address}]}` (files never opened show `network:""`).

**Sync & status.** wallet2 auto-refreshes every 2 s after open (not while waiting for Tor).
`wallet_status()` → core status `{state: no_wallet|opening|syncing|ready|closing|failed, wallet,
network, address, connected, synchronized, walletHeight, daemonHeight, watchOnly, lastError,
libraryVersion}` + (0.2.0) `torUse`, `route: direct|catch_up|waiting_for_tor|tor`, `onTor`,
`waitingForTor`, `sendsVia: node|public`, `sendHost?` + `syncPercent`, `activeNetwork`, `meta`.
`connected` now comes from a probe thread that reads wallet2's own socket every 3 s, and
`daemonHeight` is read only once synchronized, so `status()` never waits on a slow node
([L933-970](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L933-L970)).
While a build holds the wallet (~15 s) it answers `busy:true` without `synchronized`/`walletHeight`.
Rescan exists only as the core ticket `rescan`; the backend does not expose it.

**Balances.** `balances(account_index)` → `{ok, balance, unlocked, balanceXmr, unlockedXmr}`, or
`{ok:false, busy:true}` during a build. With **no wallet open it answers `"0"`**, so gate on
`wallet_status().state` first ([L672-686](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L672-L686)).

**Subaddresses.** `receive_info(account)` → `{ok, address, subaddresses:[{index, address, label}]}`;
`create_subaddress(account, label)` → `{ok, index, address}` (stored immediately);
`set_subaddress_label(account, index, label)` → `{ok, index, label}`. No method creates a new
*account*; the GUI only ever uses account 0.

**Send** ([prepare/confirm/cancel L811-895](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L811-L895),
[state machine model.rs L178-283](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/model.rs#L178-L283)):
1. `prepare_send('{"address":"…","amountXmr":"0.5"}')` or `"amount":"500000000000"` (strings;
   `amountXmr` wins), optional `"priority"` (number 0-3) and `"accountIndex"` (number) →
   `{ok, requestId:"sN"}`. Address validated against the current network. **One non-terminal send
   at a time, globally** ("a send is already in flight (sN: state)"). **New:** while
   `waitingForTor` it answers `{ok:false, code:"waiting_for_tor", error}` at once; the core refuses
   too (`waiting_for_tor:` prefix), so decoys and the broadcast only ever go over Tor on a Tor route.
2. Core builds (`create_transaction` → `MONERO_Wallet_createTransaction`, refresh paused, ~15 s) and
   **signs**. `send_status(sN)` → `{ok, requestId, state, preview?, txids?, error?}` where
   `preview = {destination, amount, amountXmr, fee, feeXmr, total, totalXmr, txCount, txids}`
   (txids are known before broadcast).
3. `confirm_send(sN)` (approver, state must be `previewed`) → `committing` → `sent` (`txids`) |
   `failed` | `unknown` ("may or may not have reached the network — check Activity"). The core's
   commit asks the node module where to send each time: with your own node and `localSends:
   servers`, it rebinds wallet2 to the public onion node through Tor for the broadcast alone, then
   back; with no SOCKS port yet it fails `waiting_for_tor:` and never falls back to your node
   ([core README L83-139](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/README.md#L83-L139)).
   The core's commit result adds `via` and `sendHost`.
4. `cancel_send(sN)` while `preparing`/`previewed`; a `previewed` send older than **120 s** becomes
   `failed: "preview expired"`. Records are never pruned (`list_sends` grows).
States: `preparing | previewed | committing | sent | failed | cancelled | unknown`.

**Sending with your own node** (new; [node README L125-149](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/README.md#L125-L149)).
When the wallet syncs from your node (local mode, or an `own` record), `set_local_sends(via)`
(custodian, refused while a wallet is open) picks `servers` (a public onion node over Tor, the
network's seeded one) or `node` (your node relays it). The default is `node` for the node in Logos
while monerod_module sends over Tor itself (`txProxy`), else `servers`. `tor_use()` and
`node_health()` carry `sends: {localSends, localSendsChosen, localSendsRecommended, sendNode}`.

**History.** `history()` → `{ok, rows:[…]}` newest first (pending/height-0 on top). Row:
`txid, direction ("in"|"out"), amount, amountXmr, fee, feeXmr, height, confirmations, timestamp,
pending, failed, unlockTime, account, paymentId, description, subaddrIndex, coinbase, destinations`.
`subaddrIndex` is a **comma-joined string** (e.g. `"3"` or `"1,4"`); `destinations` is filled only
for outgoing transfers ([model.rs L142-176](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/model.rs#L142-L176),
[core L1026-1065](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L1026-L1065)).

**Secrets.** `reveal_seed(password)` → `{ok, seed}` (fails "this wallet has no seed" for key
restores); `reveal_view_key(password)` → `{ok, viewKey, address}`; `change_password(old, new)` → job.
All custodian. Unchanged in 0.2.0.

**View-only wallets.** `restore_from_keys` without `spendKey`. `create_transaction` refuses "view-only
wallet cannot spend". There is no export-outputs / import-key-images / unsigned-tx API, so no
cold-signing workflow.

**Local vs remote node.** Node config per network (`monero_node_module.set_node_config(network,
json)`, or backend `set_node_config(json)` for the active network, custodian; both refused while a
wallet is open): `{url, onionUrl?, username?, password?, proxy?, timeoutSecs?(8), trusted?,
mode?: "remote"|"local", own?, reachThroughTor?(true), source?}`; a full replace, so omit `mode` ⇒
remote; `source:"default"` asks for the module's seeded/picked node and ignores the address fields;
`proxyRequired` is now read only to migrate old records
([node.rs L58-96](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L58-L96)).
In local mode `effective_node` returns monerod_module's `http://127.0.0.1:<rpcBindPort>`, trusted,
unproxied, and **never falls back to remote**; absent monerod_module fails within 1.5 s; refused on
regtest ([node.rs L381-411](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L381-L411)).
An `own` node at an address is routed by its address: on this computer or its network, direct; an
onion, over Tor; anywhere else over Tor unless `reachThroughTor:false`. "Use Tor for" does not apply
to it, and it never gets a catch-up node. The node must be **started before** the wallet opens
(`monerod_ui`, or `monerod_module.start(network)`); wallet2 binds its daemon at init.
`local_node()` says whether local mode can be offered; `node_health()` → `{reachable, height,
targetHeight, synced, restricted, rttMs, mode, torUse, torUseChosen, url?, catchUp?, tor?, local?,
operator?, pick?, sends?}`; a Tor route is not dialled until Tor is ready.

## 6. Using this stack from a third-party module

Assumes a core module (e.g. Nim `muster_module` using `lp_*`) plus a `ui_qml` front end.

**Call target and encoding.** Call `monero_wallet_backend`, not the core.
`lp_client_create("monero_wallet_backend", "<your_module>", nil, nil)`; `lp_invoke(client, "<method>",
argsJson, timeoutMs, …)` with `argsJson` a JSON **array** of positional args. Most backend methods
take/return `tstr`, so a JSON document arrives **double-encoded**: unwrap the JSON string, then parse
it. Example args: `prepare_send` → `["{\"address\":\"5…\",\"amountXmr\":\"0.01\"}"]`;
`create_subaddress` → `[0, "muster:req-42"]`. Core methods returning `result` apparently arrive as a
`{success, value, error}` envelope (inferred: the backend's `unwrap_result` accepts that or `{ok, result}`,
[glue.rs L204-214](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L204-L214)).
Do not call from your context-ready hook: the backend and CLI both note that calls made there
arrive before the token handshake settles and are rejected; defer to a timer/first use.
Verify identity once with `caller_identity()` → must show `kind:"module"`, else `prepare_send`
is refused.

**Unlocking without touching the password (recommended).** From the `ui_qml` side:
`logos.request("monero.wallet.unlock", {wallet: "<registry name>"}, cb)`. `monero_wallet_ui` opens
its password sheet, and answers `ok:true` only when *that* wallet ends up open; `data` is `{}`;
"another wallet is already open", "a different wallet was opened", wrong password and similar
provider errors reach you as `failed`; no wallet app installed ⇒ `unavailable`
([QML L145-163](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/qml/MoneroWalletView.qml#L145-L163),
[L290-302](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/qml/MoneroWalletView.qml#L290-L302),
[intent error codes](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md#L161-L180)).
Requires `"uses": [{"intent": "monero.wallet.unlock"}]` (objects, not strings) in the ui_qml
`metadata.json`. Get wallet names from `list_wallets()`. Intents are ui_qml↔ui_qml only.
`monero.accounts.manage` (handoff) just brings wallet management up. New in 0.2.0, the GUI holds
Create/Restore/Open on its Wallets screen until the user has chosen "Use Tor for" for that network
([README L109-115](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/README.md#L109-L115));
the intent handler opens the password sheet directly, and whether that first-run gate also holds an
intent's open back is **unverified**.

**Unlocking yourself (custodian).** Requires enrolment (§4) and passes the password as a plain
string arg your UI → your module → backend → core, across process boundaries for out-of-process
modules; never log call args (Basecamp captures module stdout/stderr into `logs/`). Custodian also
grants `reveal_seed`, node reconfiguration and now the Tor settings — far more than a payments
feature needs.

**(a) Addresses.** Check `wallet_status()` (`state` ∈ `ready|syncing`, `network` is what you
expect, `watchOnly`). Then `receive_info(0)` for the primary/subaddresses, or
`create_subaddress(0, label)` → `{index, address}` to mint one per payment request (ungated).
In 0.2.0 `receive_info`'s list read waits at most 750 ms and answers empty while a build holds the
wallet, but `create_subaddress` (and `history`) still wait for the wallet lock without that
deadline, so they can stall up to ~15 s behind a build
([core L990-1025](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L990-L1025)).

**(b) Build and send.** Check `wallet_status().waitingForTor` is false (else `prepare_send` answers
`code:"waiting_for_tor"`; under the default `identifying` that lasts until the catch-up finishes).
`prepare_send` → wait for `previewed` (poll `send_status` every ~0.7 s or
subscribe `send_status_changed`) → somebody with the approver role calls `confirm_send`. **There is
no human review for a send another module prepares in the default configuration:** the GUI is the
only approver and only tracks the `requestId` it created itself
([ui backend L383-430](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/src/monero_wallet_ui_backend.cpp#L383-L430)),
and no intent exists for "review and send". A third-party preview therefore sits unseen, blocks
every other send (including the user's), and expires after 120 s. Options:
1. Enrol yourself as approver and **draw the review yourself** (destination, amountXmr, feeXmr,
   totalXmr), calling `confirm_send` only on the user's click. Restate the GUI so it keeps its roles:
   `configure('{"approvers":["monero_wallet_ui","<you>"],"custodians":["monero_wallet_ui"]}')` —
   in-memory only; use `roles.json` to persist. Then you can also confirm the GUI's previews.
2. Headless: enrol `monero_wallet_cli`; an operator runs `logosctl call monero_wallet_cli confirm sN`
   (it also emits `prompt` events for previews built by other modules,
   [CLI README L58-62](https://github.com/logos-co/logos-monero-wallet-cli/blob/f1ea8a4825a3bd28e15750d5af7739e1205b6a61/README.md#L58-L62)).
Handle `unknown` as "possibly broadcast" (re-read `history`, never auto-retry), and expect
"a send is already in flight" when the user is mid-send.

**(c) Incoming payments.** No per-transaction event. Poll `history()` and match `direction:"in"`,
`account`, and `subaddrIndex` (string) against the subaddress you issued; use `confirmations` /
`pending` / `unlockTime` for settlement and `balances().unlocked` for spendability. Use
`balance_changed` (account 0 only) or `sync_progress` as a cheap trigger. Whether unconfirmed
(mempool) incoming transfers appear in `history` is unverified.

**Events** (backend, snake_case; `lp_subscribe` delivers a JSON array of args):
`wallet_state_changed(payload)` (wallet_status shape), `sync_progress(payload)`
`{walletHeight, daemonHeight, percent, synchronized}`, `balance_changed(payload)` `{balance,
unlocked}` (account 0), `send_status_changed(request_id, state)`, `job_finished(job_id, state)`.
They come from a 1 s reactor; status/sync/balance on every 3rd tick
([L290-477](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L290-L477)).
Core events are camelCase (`walletStateChanged`, `jobFinished`). Keep a polling backstop: UI
plugins report subscriptions refused when armed before the registry handshake settles. No event
announces the move onto Tor; watch `route` in `wallet_status`.

**Timeouts.** lp default deadline 20 s. Core reads wait ≤750 ms then answer busy/empty
([L92-95](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L92-L95));
build ≈15 s; open against a remote node ≈2.6 s plus up to 14 s for mainnet's node check, first scan
minutes; a stalled catch-up gives way to Tor after 90 s; on Tor the core re-asks the node module
every 60 s; the node module asks `tor_module` (1 s budget) every 2 s until Tor is ready, then every
30 s; node RPC timeout 8 s (15 s over Tor); local-node lookups 1.5 s; preview TTL 120 s; the backend
fails a job after ~5 s of an unreachable engine (a commit becomes `unknown`). Tor's first join takes
about 14 s, later ones under 1 s ([tor_module](platform.md#shared-tor-tor_module-and-tor_ui)).

**metadata.json.** Core module: `"dependencies": [{"name": "monero_wallet_backend", "version": "~0.2.0"}]`
(pulls core + node + `tor_module`; see [guides/calling-official-modules.md](../guides/calling-official-modules.md)).
Add `monero_wallet_core_module` / `monero_node_module` only if you call them directly (required
under `--access-policy enforce`). The backend does **not** pull `monero_wallet_ui`; without it the
default roles name an absent module and nobody can open a wallet or approve until `configure`.
Nor does it pull `tor_ui`, so without it "Manage Tor…" in the GUI gets `unavailable`.
ui_qml: `"uses": [{"intent": "monero.wallet.unlock"}]`.

**Shared session.** One open wallet per device instance, shared with the GUI: the user closing or
switching wallets ends your session, and you see what they opened (check `wallet` and `network`).

## 7. Configuration & persistence

- **Networks:** wallet side `mainnet|stagenet|testnet|regtest` (regtest uses mainnet address
  rules); monerod_module `mainnet|stagenet|testnet` only. Backend active network persisted in
  `settings.json` (`{"activeNetwork"}`), default stagenet.
- **Default endpoints** (seeded per-field-if-absent by `init_defaults`, which the backend triggers
  when the node registry is `unconfigured`; each network's direct node and onion node are two
  different operators', so the catch-up node never sees the sends,
  [node.rs L979-997](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L979-L997)):
  mainnet `https://xmr-node.cakewallet.com:18081` + plowsof's onion `…:18089`; stagenet
  `https://node.sethforprivacy.com:38089` + plowsof's onion `…:38089`; testnet
  `https://node.sethforprivacy.com:28089` + plowsof's onion `…:28089`; regtest
  `http://127.0.0.1:18081` (trusted). Records seeded on the 0.1.x `*.monerodevs.org` defaults move
  to these on load; a node you set is left alone. **Mainnet** seeded records now move among three
  operators (Cake Wallet, Seth For Privacy, plowsof) by health, checked in `effective_node`; the
  stored node stays while it passes, and only nodes you did not set are ever probed or moved
  ([node README L74-108](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/README.md#L74-L108)).
  Stagenet and testnet still have no automatic failover.
- **Proxy:** `proxy` now means *which Tor*: empty or `tor` = the built-in Tor (`tor_module`'s SOCKS
  port, read from its `status()`), else your own `socks5h://host:port` (`socks5://` is stored as
  `socks5h://`; `http`/`https` proxies are no longer accepted). Every Tor route is fail-closed. The
  core hands wallet2 the proxy as `host:port` (scheme stripped); with a node module that predates
  "Use Tor for" it keeps the old 10 s connect check under `proxyRequired`
  ([L602-612, L681-695](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L602-L695)).
- **Trusted daemon:** set only on a direct route when config says `trusted` **and** the URL is
  loopback; the catch-up node, onion nodes and a public send node are always untrusted.
- **Auth:** node module supports none or HTTP Basic (sent only to `url`, never to a different onion
  node); monerod `--rpc-login` (Digest) errors.
- **monerod_module config** (`configure(network, {…})` merges; unknown keys, wrong types and
  `txProxy:true` off mainnet refused; [monerod_settings.cpp L54-137](https://github.com/logos-co/logos-monerod-module/blob/b921a3f9f000db15cdb37209de27f1e15e5a0639/src/monerod_settings.cpp#L54-L137)):
  `dataDir` (`<instance>/chain`), `rpcBindPort` 18081/38081/28081, `p2pBindPort` 18080/38080/28080,
  `pruneBlockchain` (true on mainnet, ~60 GB vs ~250 GB), `outPeers/inPeers/limitRateUp/limitRateDown`
  (-1 = monerod default), `noIgd` true (still passed as `--no-igd`; Monero removed UPnP in v0.18.5.0,
  so it should do nothing (inferred)), `offline` false, `logLevel` 0, `proxy` (all P2P through that
  SOCKS proxy), and **`txProxy`** (new; true on mainnet, refused elsewhere because monerod knows no
  Tor seed nodes off mainnet). RPC always binds `127.0.0.1`; `--no-zmq --check-updates=disabled`;
  one node at a time. With `txProxy` on the node **always** starts with `--tx-proxy=tor,<SOCKS>,10`,
  at `tor_module`'s port or `127.0.0.1:9250` when it does not answer, so its own transactions go to
  Tor peers only and wait (in the pool, retried, dropped after 3 days) rather than leave in the
  clear; blocks still sync over the ordinary network. It restarts itself when Tor's port moves
  ([monerod README L40-157](https://github.com/logos-co/logos-monerod-module/blob/b921a3f9f000db15cdb37209de27f1e15e5a0639/README.md#L40-L157)).
  `status()` adds `tipAgeSecs` (monerod's `synchronized` stays true with zero peers) and `txProxy`,
  `txProxySocks`, `txProxyPeers`, `txProxyWaiting`, `txProxyReason`, `txProxyRestart`.
- **Files** (each under that module's instance persistence path, inside Basecamp's
  `module_data/` — `~/.local/share/Logos/LogosBasecamp[Dev]/module_data/…` on Linux; exact subpath
  unverified): core `wallets/<name>`, `<name>.keys`, `<name>.address.txt`; backend `wallets.json`
  (registry, never secrets), `settings.json`, optional `roles.json`; node `monero_nodes.json`
  (includes RPC password), `monero_tor.json` (`{networks: {<net>: {torUse, torUseChosen, existing,
  localSends?}}}`), optional `callers.json`; monerod `monerod.json`, `chain/`,
  `monerod-<network>.log`, `unload.log`.
- **Build:** logos-monero-nix builds Monero v0.18.5.4 (`85f036b` + monero_c `v0.18.5.3-RC1`'s 21
  patches; 0.1.1 had `22578c3f`, v0.18.5.3) once into `libmonero_wallet2_api_c` (wallet) and
  `libmonerod_c` (daemon, C ABI in
  [shim/monerod_c.h](https://github.com/logos-co/logos-monero-nix/blob/f8aa90321fdd13170c9ab8c493e90839d14c34b4/shim/monerod_c.h#L31-L46));
  consensus code is asserted vanilla
  ([README L1-36](https://github.com/logos-co/logos-monero-nix/blob/f8aa90321fdd13170c9ab8c493e90839d14c34b4/README.md#L1-L36)).
  The core still reports `libraryVersion` as monero_c `0.18.5.3-RC1`.

## 8. Gotchas and open questions

- **Role gate is not a security boundary** against co-loaded modules (§4): core and monerod are
  ungated, the node module gates only its Tor and lock calls, `configure` is ungated, `txHandle`s
  are sequential and receipt-free. Treat "a module that can reach `monero_wallet_core_module` while
  a wallet is open can spend it" as the threat model until upstream closes this. Still true at 0.2.0.
- **No approval path for third-party sends** in the GUI; a prepared-but-unapproved send blocks
  every other send for up to 120 s. Any named module can `cancel_send` anyone's send.
- The approver can confirm **any** previewed send; previews are not bound to their requester and
  `send_status` does not say who requested it.
- **Sends wait for Tor.** Under the default `identifying`, no send can be prepared until the wallet
  has caught up and moved to the onion node; under `all`, until Tor is ready. A fresh install with no
  `tor_module` reachable waits indefinitely (`waiting_for_tor`); `none` is the only route that
  never needs it. The CLI cannot change the setting (it relays no Tor method), so a headless setup
  needs `tor_module` staged or a custodian that calls `set_tor_use`.
- **Turning Tor's SOCKS port off** in `tor_ui` blocks every built-in-Tor route (the node module
  then has no port to hand out); wallets fail closed rather than go direct.
- Wallet2 binds its daemon at init: configure and reach the node **before** opening; node and Tor
  changes are refused while a wallet is open. A catch-up node that stops delivering blocks is
  abandoned for Tor after 90 s, and a seeded mainnet onion that stops answering is re-picked within
  ~60 s; a direct (`none`) or own node that is dead at open still leaves the wallet disconnected.
- From reading (untested): the core calls `MONERO_Wallet_init` with empty daemon username/password
  and `use_ssl=false` on a scheme-stripped `host:port`
  ([L668](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L668)),
  so a Basic-auth node that the node module can reach may not authenticate for the wallet itself.
  The 0.2.0 seeded direct nodes are `https://`; that they work rests on wallet2 detecting TLS on its
  own, which is **unverified** here (the core's Tor doctests use plain-http fronts).
- `balances` = `"0"` with no wallet open; `""`/`busy` during builds. Never read busy as zero.
- `restoreHeight` must be a number; numbers in `priority`/`accountIndex`, strings for amounts.
- Default network is **stagenet**; mainnet requires a custodian `set_active_network("mainnet")`.
- `balance_changed` covers account 0 only; no account creation API; no sweep-all, multisig,
  tx proofs, integrated addresses or address book (per CLI README). Core accepts a `paymentId` on
  `create_transaction` but the backend's `prepare_send` does not forward it.
- `logosctl` daemon publishes every method reply on the module's channel — a `reveal_seed` reply is
  the seed; watch `monero_wallet_cli` only with `--event prompt`
  ([CLI README L99-101](https://github.com/logos-co/logos-monero-wallet-cli/blob/f1ea8a4825a3bd28e15750d5af7739e1205b6a61/README.md#L99-L101)).
- The "no secret in a `.rep` PROP" rule for `monero_wallet_ui` is agreed but **not enforced** yet
  ([README L21-34](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/README.md#L21-L34)).
  The new `torUseJson` PROP carries no secret; `nodeConfigJson` still carries `hasPassword` only.
- Core doc comments under-document `history()` (it also returns `coinbase`, `description`,
  `subaddrIndex`, `destinations`, `account`), `subaddresses()` (also `label`) and, new in 0.2.0,
  `status()` (also `torUse`, `route`, `onTor`, `waitingForTor`, `sendsVia`, `sendHost`).
- `monerod_module.rpcEndpoint(network)` returns the configured loopback URL whether or not the
  node is running that network; `node_health` / `local_node` tell you if it actually answers.
- A local node's own payments wait for a Tor peer under `txProxy`: the first one can take minutes
  (400 s measured on a fresh mainnet node, per its README), and the wallet shows the payment as
  pending meanwhile; `txProxyWaiting`/`txProxyReason` say why.
- Open: mempool visibility of incoming transfers in `history`; whether the `originModule` string
  passed to `lp_client_create` is checked against the caller's token (identity is host-pushed per
  token per logos-cpp-sdk `logos_caller.h`, but this was not traced end to end); the exact
  `module_data/` subpath per module instance.
