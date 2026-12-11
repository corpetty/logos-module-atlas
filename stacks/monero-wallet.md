# Monero wallet stack

**Pinned at:** Basecamp 0.4.2 (`12e3506`); monero_node_module 0.2.0 (`179c0a8`), monero_wallet_backend 0.2.0 (`34f2c86`), monero_wallet_cli 0.2.0 (`f1ea8a4`), monero_wallet_core_module 0.2.0 (`590f065`), monero_wallet_ui 0.2.0 (`c90c102`), monerod_module 0.2.0 (`b921a3f`), monerod_ui 0.2.0 (`1068ae8`).

Seven catalog packages, none bundled in Basecamp 0.4.2, all `0.2.0`, published 2026-11-28 (the
previous release, 0.1.1, was 2026-10-07). What 0.2.0 changed from 0.1.1:

- **"Use Tor for"** (`all`, `identifying` or `none`, per network) now decides where wallet2
  connects, over the Tor that comes with Logos (`tor_module` 0.2.0, Arti in-process, a new
  required dependency of the node module; see [platform.md](platform.md)). A fresh install
  defaults to `identifying`: catch up from a direct node, then everything else, sends included,
  over an onion node. Tor routes never fall back to direct (§4).
- The public defaults are now a TLS direct node plus an onion node from a second operator on
  each network, and mainnet's seeded node is re-picked by health among three operators (§7).
- **Your own node**, at an address (`own`) or in Logos (local mode), and **Sending payments**:
  through a public onion node, or through your node. `monerod_module` gained `txProxy` (on by
  default on mainnet): the node sends its own transactions to Tor peers only.
- New gates: the node module takes `set_tor_use` / `set_local_sends` only from the backend and
  `set_wallet_open` only from the core; the backend's custodian list adds the same two setters.
- Bundled Monero v0.18.5.3 → v0.18.5.4. Every `metadata.json` range is now `~0.2.0`.

Unchanged: keys stay in wallet2 inside the core (no Monero module uses `signer_manager_module`
or `keystore_module`), the backend role gate, the send state machine, the core's contract, and
the ungated paths listed in §4. The source is the commits in `registry.json`:

| catalog name | repo @ pinned commit |
|---|---|
| `monero_wallet_core_module` | [logos-monero-wallet-core-module@590f065](https://github.com/logos-co/logos-monero-wallet-core-module/tree/590f065f28716ff0a51ca2e0fbfde255b936e890) |
| `monero_wallet_backend` | [logos-monero-wallet-backend@34f2c86](https://github.com/logos-co/logos-monero-wallet-backend/tree/34f2c86decec60d93df230653d2957f8432e74ee) |
| `monero_node_module` | [logos-monero-node-module@179c0a8](https://github.com/logos-co/logos-monero-node-module/tree/179c0a867b532841ce85c76861ba448b9b9eeb63) |
| `monerod_module` | [logos-monerod-module@b921a3f](https://github.com/logos-co/logos-monerod-module/tree/b921a3f9f000db15cdb37209de27f1e15e5a0639) |
| `monerod_ui` | [logos-monerod-ui@1068ae8](https://github.com/logos-co/logos-monerod-ui/tree/1068ae89efbb76a316cdac69cae9b3361fd75bf0) |
| `monero_wallet_ui` | [logos-monero-wallet-ui@c90c102](https://github.com/logos-co/logos-monero-wallet-ui/tree/c90c10293153e33de183d76e1604e8cb86bb892e) |
| `monero_wallet_cli` | [logos-monero-wallet-cli@f1ea8a4](https://github.com/logos-co/logos-monero-wallet-cli/tree/f1ea8a4825a3bd28e15750d5af7739e1205b6a61) |
| (dependency, platform stack) | `tor_module` [logos-tor-module@8a2ff25](https://github.com/logos-co/logos-tor-module/tree/8a2ff25e6229293431293d31ed50b3f3bc1dfebc) |
| (build input) | [logos-monero-nix@f8aa903](https://github.com/logos-co/logos-monero-nix/tree/f8aa90321fdd13170c9ab8c493e90839d14c34b4) (pinned by both monerod_module and the wallet core) |

## 1. Design in one paragraph

`monero_wallet_core_module` (C++) wraps monero_c, the C ABI of Monero's own `wallet2_api.h`
(Monero v0.18.5.4 with monero_c `v0.18.5.3-RC1`'s patches, built from source by
logos-monero-nix, LGPL-3.0, dynamically linked), and is the only process that holds a wallet
password, seed or key. It holds **exactly one open wallet per instance**; every long wallet2 call
(open/create/restore/close/rescan/build/commit/change password) is a **ticket** (`startJob` →
`jobStatus` → `jobResult` → `ackJob`) served by one worker thread, while reads answer directly
([README L8-25](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/README.md#L8-L25)).
`monero_wallet_backend` (Rust) is the coordinator every surface is meant to use: wallet registry,
sync/balance poller turned into events, history normalisation, and a **build → review →
broadcast** send state machine, behind a role gate (custodian / approver)
([README](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/README.md#L3-L32)).
`monero_node_module` (Rust) owns each network's node record and its "Use Tor for" setting, and
answers `effective_node`: where wallet2 should dial and through which SOCKS port. It never runs a
node and never sends anything in the clear on a Tor route. The wallet core moves wallet2 between
the routes it is given (catch-up node → onion node), and only ever toward Tor. `monerod_module`
runs monerod in-process via `libmonerod_c`. Two surfaces sit on the backend: `monero_wallet_ui`
(GUI, holds both roles by default) and `monero_wallet_cli` (headless relay for `logosctl`). The
review step governs **broadcast, not signing**: the engine signs when it builds the preview.

## 2. Modules

| module | type / interface | role | holds key material? | depends on (metadata.json) |
|---|---|---|---|---|
| `monero_wallet_core_module` | core / universal (C++) | wallet2 engine, tickets, reads, seed/view-key reveal; follows the node module's route; sends through a public node when told | **Yes**: password (transiently), keys in wallet2, wallet files | `monero_node_module ~0.2.0` |
| `monero_wallet_backend` | core / cdylib (Rust) | registry, roles gate, poller → events, send state machine; relays "Use Tor for" and "Sending payments" for the active network | No (passwords pass through as call args, not stored) | `monero_wallet_core_module ~0.2.0`, `monero_node_module ~0.2.0` |
| `monero_node_module` | core / cdylib (Rust) | per-network node record, "Use Tor for", mainnet public-node pick, own-node routing, "Sending payments", monerod JSON-RPC client | No (but stores daemon RPC username/password in plaintext) | `tor_module ~0.2.0`; optional `monerod_module ~0.2.0` |
| `monerod_module` | core / universal (C++) | in-process monerod, per-network config, start/stop/status/log; `txProxy` sends the node's own transactions to Tor peers only | No | none (calls `tor_module` by name, undeclared) |
| `monero_wallet_ui` | ui_qml | the wallet GUI and its Node sheet; default custodian + approver; provides `monero.wallet.unlock`, `monero.accounts.manage`; uses `monero.node.configure`, `tor.manage` | No (password is a SLOT arg; seed a SLOT return) | backend, core, node, each `~0.2.0` (calls only the backend) |
| `monerod_ui` | ui_qml | local node manager, `txProxy` switch, Restart; provides `monero.node.configure` (handoff) | No | `monerod_module ~0.2.0` |
| `monero_wallet_cli` | core / cdylib (Rust) | headless relay of backend methods for `logosctl`; needs both roles enrolled; does not change "Use Tor for" | No (passwords via `@file`, scrubbed after use) | `monero_wallet_backend ~0.2.0` |

Canonical contracts: `modules/<name>/<name>.lidl`. The derived `.lidl` of the three Rust modules
prints `depends []` even though `metadata.json` declares dependencies. Every dependency entry is an
object `{"name", "version"}`, and Basecamp refuses to load a module against an installed dependency
outside its range. `~0.2.0` admits `0.2.x` only, so the seven packages move together: a 0.1.x
module will not load beside a 0.2.0 dependency, and neither will a module of yours that still
declares `~0.1.0` on any of them. `tor_module` is catalog-only (not bundled in Basecamp 0.4.0) and
comes in as the node module's dependency.

## 3. Dependencies and call direction

```mermaid
flowchart LR
  WUI["monero_wallet_ui (ui_qml)"] -->|lp calls| BE["monero_wallet_backend<br/>roles, registry, send SM"]
  CLI["monero_wallet_cli (core)"] -->|lp calls| BE
  X["third-party module<br/>(e.g. muster_module)"] -->|intended path| BE
  X -.->|ungated bypass| CORE
  BE --> CORE["monero_wallet_core_module<br/>wallet2 via monero_c<br/>KEYS + PASSWORD"]
  BE --> NODE["monero_node_module<br/>node record + Use Tor for"]
  CORE -->|"effective_node: at open, every 60 s on Tor, at each commit<br/>set_wallet_open"| NODE
  NODE -->|"status(): SOCKS port, ready?"| TOR["tor_module (platform)<br/>Arti, SOCKS on loopback"]
  NODE -.->|"optional dep: rpcEndpoint/status/getConfig, 1.5 s budget"| MD["monerod_module<br/>libmonerod_c in-process"]
  MD -.->|"status(), status_changed (undeclared)"| TOR
  DUI["monerod_ui (ui_qml)"] --> MD
  WUI -.->|"intent monero.node.configure"| DUI
  WUI -.->|"intent tor.manage"| TUI["tor_ui"]
  CORE ==>|"identifying: catch-up, direct"| DIRECT[("public node, direct (TLS)")]
  CORE ==>|"all, or identifying once caught up: wallet2 via SOCKS"| TOR
  TOR ==> ONION[("onion node")]
  CORE ==>|"local mode: http://127.0.0.1:18081/38081/28081"| MD
  MD ==>|"--tx-proxy: its own transactions to Tor peers"| TOR
  NODE ==>|"health/get_info, on the route's node"| DIRECT
```

The wallet's own chain traffic is wallet2 → daemon directly, or wallet2 → `tor_module`'s SOCKS
port → onion node; the node module only supplies the endpoint and SOCKS port (and does its own
health/RPC calls on the same route). It reads the SOCKS port from `tor_module.status()`, which also
starts an idle Tor. The Monero modules use the SOCKS port, not `tor_module`'s per-module HTTP
request API, because wallet2's connections are not plain HTTP requests made over IPC.

## 4. Trust boundaries

**Who holds secrets.** Password: typed into `monero_wallet_ui` (or a CLI `@file`), passed as a
string argument UI → backend → core, used by wallet2, never stored or cached
([core impl.h L20-22](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/monero_wallet_core_impl.h#L20-L22)).
Seed/view key leave only via `revealSeed(password)` / `revealViewKey(password)`, which re-verify
the password against the `.keys` file
([wallet_runtime.cpp L1070-1085](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L1070-L1085)).
No method returns the spend key. Wallet files are chmod 0600
([L720-724](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L720-L724))
in a 0700 dir ([impl.cpp L51-55](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/monero_wallet_core_impl.cpp#L51-L55)).
0.2.0 does not move signing anywhere: no Monero module depends on or calls `signer_manager_module`
or `keystore_module` at these commits (the keystore appears only in comments, as the model the
backend's gate mirrors), and the UI README explains
why a separate signer surface has nothing to approve once a wallet is unlocked
([README L7-19](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/README.md#L7-L19)).
The daemon RPC password lives in plaintext in the node module's `monero_nodes.json`;
`monero_node_module.get_node_config` returns it unredacted to any caller. Only the backend's
`node_config` redacts it to `hasPassword`
([backend glue.rs L728-748](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L728-L748)).

**Caller identity.** The backend reads the host-pushed caller (`logos_rust_sdk::current_caller()`:
`Unknown | HostAnchor | Module{name} | Derived{parent,leaf} | Operator{name}`) and only a plain
`Module(name)` can hold a role or request a send; the host anchor (shell, `logoscore`/`logosctl`
CLI tokens) is always refused
([glue.rs L182-190](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L182-L190),
[gate.rs L99-133](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/gate.rs#L99-L133)).
`caller_identity()` reports what you authenticated as. The node module now checks its caller on
three methods (below). The core, monerod and CLI modules check none.

**Backend role gate** ([gate.rs L8-17, L99-133](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/gate.rs#L8-L133)):

| gate | methods | default holders |
|---|---|---|
| custodian | `open_wallet`, `create_wallet`, `restore_from_seed`, `restore_from_keys`, `change_password`, `reveal_seed`, `reveal_view_key`, `set_active_network`, `set_node_config`, `set_tor_use`, `set_local_sends` | `["monero_wallet_ui"]` |
| approver | `confirm_send` | `["monero_wallet_ui"]` |
| either role | `close_wallet` | — |
| any named module | `prepare_send`, `cancel_send` (for **any** request id, not just your own) | — |
| ungated | `configure`, `caller_identity`, `list_networks`, `list_wallets`, `job_status`, `wallet_status`, `balances`, `receive_info`, `create_subaddress`, `set_subaddress_label`, `history`, `address_valid`, `node_health`, `node_config`, `local_node`, `tor_use`, `send_status`, `list_sends`, `format_xmr`, `parse_xmr` | — |

Refusals are the opaque `{"ok":false,"error":"not authorized"}`. The three node setters are also
refused while the core reports any state but `no_wallet` / `failed`
([L219-224](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L219-L224)).

**Node module gate (new in 0.2.0)**
([gate.rs](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/gate.rs#L1-L52),
[glue.rs L155-162, L248-276](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/glue.rs#L155-L276)):
`set_tor_use` and `set_local_sends` admit only the caller `monero_wallet_backend`; `set_wallet_open`
only `monero_wallet_core_module`. A `callers.json` in the node module's instance dir
(`{"modules":[...], "allowHost": true}`, meant for tests) admits more; an absent or unreadable file
means the defaults. Every other node method is still ungated, including `set_node_config`,
`remove_node_config` and `init_defaults`.

**`configure` is ungated**: "any caller can name itself custodian. Protecting it is deferred,
not refuted" ([glue.rs L22-30](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L22-L30)).
It is TOTAL (a role not named is held by nobody) and in-memory only; persistent roles come from
`roles.json` in the backend's instance dir, read once at load (absent → defaults; unreadable →
both roles empty) ([L493-503](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L493-L503)).

**Receipts.** Core tickets return `{jobId:"jN", receipt:<32 hex>}`; the receipt gates only
`jobStatus/jobResult/ackJob/cancelJob` of that ticket, so a job id seen on the event plane is
useless alone ([wallet_runtime.cpp L332-392](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L332-L392)).
It does **not** gate wallet operations: `commit_transaction` takes only `txHandle`, which is
sequential (`tx1`, `tx2`, …) and not bound to the creating ticket
([L805, L817-863](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L805-L863)).
The backend hides core receipts and exposes its own `bN` job ids and `sN` send ids, both readable
by anyone.

**Inter-module access.** Basecamp's `--access-policy` is still **off by default** (0.4.0 restricts
only `package_manager` and `package_downloader`): any loaded module may call any other. With
`enforce`, a module may call only what its `metadata.json` declares
([Basecamp README L421-482](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L439-L500)).
`monerod_module` calls `tor_module` by name without declaring it, so under `enforce` that call
should be refused and `txProxy` falls back to `127.0.0.1:9250` (inferred, not run). Whether the
derived allow-list admits the node module's *optional* `monerod_module` is unverified.

**Network privacy: "Use Tor for".** One setting per network, stored by the node module, chosen in
the wallet's Node sheet ([node README L22-72](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/README.md#L22-L72),
[core README L27-66](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/README.md#L27-L66),
[plan() L378-411](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L378-L411)):

| `torUse` | wallet2 dials | who learns what |
|---|---|---|
| `all` | the onion node (`onionUrl`) through the SOCKS port, from the open | No node learns your IP. Your ISP sees Tor, not Monero. Slowest; stops while Tor is down |
| `identifying` (fresh-install default) | the direct node (`url`, untrusted) until wallet2 is synchronized, then the onion node over Tor for refresh, decoys (`get_outs`) and sends | The catch-up node sees your IP, that you open a Monero wallet, when, and the block you start from. It never sees decoy requests or broadcasts: the onion node does, without your IP, and the defaults put the two halves on two operators |
| `none` | the direct node; Tor is never started for the wallet | The node sees your IP with your sends and the outputs they spend |

Whatever the mode, a node on your own network (loopback, private and link-local addresses,
`.local`, `.lan`, `.home.arpa`) is dialled directly, an onion `url` only over Tor (refused in
`none`), and local mode is always direct. A node you run at an address (`own: true`) is routed by
its address alone: your network direct, an onion over Tor, anywhere else over Tor unless
`reachThroughTor` is off; "Use Tor for" does not apply to it.

*Fail-closed, as read in the code.* Every Tor route has `proxyRequired: true`. The node module's
own calls on a Tor route build their client only through a SOCKS port that is ready, and error out
otherwise ([socks() L413-427](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L413-L427),
[proxy.rs L59-85](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/proxy.rs#L59-L85)).
While the built-in Tor is joining, `effective_node` answers `proxy: "tor"`, `torReady: false`, and
the core opens wallet2 offline with a proxy address that never connects (route `waiting_for_tor`)
until Tor is ready. Once on Tor, a stopped Tor or a closed SOCKS port leaves wallet2 disconnected;
nothing switches it back to direct ([tick/moveToTor L480-562](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L480-L562)).
`create_transaction` and `commit_transaction` fail with an error starting `waiting_for_tor:` while
the route is `catch_up` or `waiting_for_tor`. In `identifying`, a catch-up node that delivers no new
block for 90 s is dropped (its socket shut) and the catch-up continues over Tor. What is *not*
covered: the `identifying` catch-up is deliberately direct on every open, and on mainnet the
node module's health pick may probe the other operators' direct nodes from your IP when the stored
one fails (§7).

*Limits on what Tor gives you here* (from reading, not tested):
- `tor_module`'s SOCKS port takes no authentication, and "streams without credentials can share
  circuits with each other" ([tor README L84-110](https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/README.md#L84-L110)).
  Neither wallet2 nor the node module sends SOCKS credentials (`normalize_proxy` refuses a `user@`),
  nor does monerod's `--tx-proxy`. So the wallet, the node module's checks, monerod's own
  transactions and any other program using the port can share circuits; the per-module circuit
  isolation `tor_module` gives its IPC callers does not apply.
- Direct TLS nodes are not authenticated: the node module accepts any certificate on an `https://`
  node ([proxy_cfg](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L101-L107)),
  and wallet2 connects with its default SSL `autodetect`, which does not verify either (Monero's
  `WalletImpl::doInit` ignores the core's `use_ssl=false`;
  [wallet.cpp L2579-2582](https://github.com/monero-project/monero/blob/85f036ba7019cd36f08e8a38a27c37ea7b522618/src/wallet/api/wallet.cpp#L2579-L2582),
  [wallet2.h L1075-1080](https://github.com/monero-project/monero/blob/85f036ba7019cd36f08e8a38a27c37ea7b522618/src/wallet/wallet2.h#L1075-L1080);
  monero_c's patches not checked). TLS hides the traffic from passive observers, not from a
  man in the middle.

*Sending payments with your own node* ([node README L125-149](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/README.md#L125-L149),
[core README L83-116](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/README.md#L83-L116)).
With your own node (local mode or `own`), `localSends` decides the broadcast: `servers` sends it to
the network's default onion node (on mainnet plowsof's) over Tor; `node` sends it through your node,
which relays it from your IP, or to Tor peers only when it is the node in Logos running with
`txProxy`. The default is `node` while the node in Logos has `txProxy` on, else `servers`. With
`servers` the core rebinds wallet2 to the onion node for the commit alone and then back; it never
falls back to your node, and fails `waiting_for_tor:` while Tor is not ready. Building the
transaction (decoys) still uses your node. `txProxy` holds a payment in the node's pool, never in
the clear, until a Tor peer connects; the wallet just sees it pending
([monerod README L40-132](https://github.com/logos-co/logos-monerod-module/blob/b921a3f9f000db15cdb37209de27f1e15e5a0639/README.md#L40-L132)).
`txProxy` is mainnet-only: monerod knows no Tor seed peers for stagenet or testnet.

**What a malicious (or buggy) loaded module can do today** (default policy, or enforce + it
declares the module it calls):
- Via the **core directly**, while any wallet is open: `startJob("create_transaction", …)` then
  `startJob("commit_transaction", {txHandle})`: spend with no password and no approver; or commit
  the `txHandle` of a preview the user is still reviewing; `close_wallet`; `rescan`.
- Via the backend: `configure` itself into approver/custodian (and evict the GUI), then
  `set_tor_use("none")` or `set_local_sends`; cancel anyone's send; occupy the single send slot;
  read full history, balances, all subaddresses (a privacy leak for a privacy coin); mint
  subaddresses / relabel them.
- Via the node module, while no wallet is open on that network: `set_node_config` (no gate, so it
  bypasses the backend's custodian check) to point the next open at an attacker's node, and route
  it directly whatever "Use Tor for" says by saving it as `own: true, reachThroughTor: false` or at
  a LAN address; read the stored RPC password. `remove_node_config` is neither gated nor locked:
  with a wallet open it makes the next commit fail ("cannot tell where to send").
- Via `monerod_module.configure("mainnet", {"txProxy": false})` (ungated): the node's own
  transactions go out from your IP after its next start, including payments already waiting.
- Via `monero_wallet_cli` once enrolled: it is a confused deputy. It relays custodian/approver
  calls for **whoever calls it** (no caller check; [glue.rs L182-280](https://github.com/logos-co/logos-monero-wallet-cli/blob/f1ea8a4825a3bd28e15750d5af7739e1205b6a61/rust-lib/src/glue.rs#L182-L280)).
- Guess the wallet password through `revealSeed`; no attempt limit was found (unverified beyond
  reading `verifyPassword`).

So the role gate and the node module's caller checks separate the honest surfaces; they are not a
boundary against co-loaded code.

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

**Choosing "Use Tor for".** `tor_use()` → `{ok, network, torUse, torUseChosen, existing, sends?}`
for the active network; `set_tor_use(mode)` (custodian) stores `all|identifying|none`, refused while
a wallet is open ("Close your open accounts to change this.")
([L788-809](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L788-L809)).
`torUseChosen: false` means nobody has chosen yet: the GUI then holds Create / Restore / Open on
its Wallets screen until the user saves the Node sheet once per network
([UI README L62-123](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/README.md#L62-L123)).
The backend itself does not wait for the choice; an unchosen network routes as `identifying` (fresh)
or as it did before 0.2.0 (`existing: true`, §7).

**Create / restore** (custodian; all start a job and return `{ok, jobId:"bN"}`):
- `create_wallet(name, password, label)`: on the active network; language fixed to English.
- `restore_from_seed('{"name","password","seed":"<25 words>","restoreHeight":<number>,"seedOffset"?,"label"?}')`
- `restore_from_keys('{"name","password","address","viewKey","spendKey"?,"restoreHeight":<number>,"label"?}')`: omit/empty `spendKey` ⇒ view-only.
- `restoreHeight` must be a JSON **number** (`as_u64`; anything else becomes 0 = scan from genesis,
  hours; over Tor in `all`, longer) ([L593-618](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L593-L618)).
- Names may not contain `/` or `..`; create/restore fail if the name exists. A created/restored
  wallet is left **open**.

**Open / close.** `open_wallet(name, password)` (custodian) → job. The registry refuses a wallet
known to belong to another network; the core then checks wallet2's nettype after decrypting
([wallet_runtime.cpp L655-662](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L655-L662)).
The core asks `effective_node` first and picks its route from the answer
([L610-618](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L610-L618)),
then reports `set_wallet_open(network, true)` to the node module, which locks "Use Tor for" and
`localSends` on every network and that network's node record until the close.
Refused with "a wallet is already open; close it first" if any wallet is open.
`close_wallet()` (either role) → job; stores, closes, drops pending transactions, unlocks.
`job_status("bN")` → `{ok, jobId, kind, state: queued|running|done|failed, result?, error?}`;
open-like results are `{name, network, address, watchOnly}`.
`list_wallets()` → `{wallets:[{name, network, label, viewOnly, restoreHeight, address}]}` (files
never opened show `network:""`).

**Sync & status.** wallet2 auto-refreshes every 2 s after open. `wallet_status()` → core status
`{state: no_wallet|opening|syncing|ready|closing|failed, wallet, network, address, connected,
synchronized, walletHeight, daemonHeight?, watchOnly, lastError, libraryVersion, torUse, route:
direct|catch_up|waiting_for_tor|tor, onTor, waitingForTor, sendsVia?, sendHost?}` + `syncPercent`,
`activeNetwork`, `meta` ([statusLocked/status L933-970](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L933-L970)).
`connected` and `daemonHeight` now come from a probe thread every 3 s: `connected` is "this process
holds a socket to the node", which on a Tor route is the SOCKS port, not the onion node
([probeMain L448-475](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L448-L475));
`daemonHeight` is absent until read. While a build holds the wallet (~15 s) it answers `busy:true`
with no `synchronized`/`walletHeight`. Rescan exists only as the core ticket `rescan`; the backend
does not expose it.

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
   at a time, globally** ("a send is already in flight (sN: state)"). While the core reports
   `waitingForTor` it answers `{ok:false, code:"waiting_for_tor", error}` instead.
2. Core builds (`create_transaction` → `MONERO_Wallet_createTransaction`, refresh paused, ~15 s) and
   **signs**. `send_status(sN)` → `{ok, requestId, state, preview?, txids?, error?}` where
   `preview = {destination, amount, amountXmr, fee, feeXmr, total, totalXmr, txCount, txids}`
   (txids are known before broadcast).
3. `confirm_send(sN)` (approver, state must be `previewed`) → `committing` → `sent` (`txids`) |
   `failed` | `unknown` ("may or may not have reached the network — check Activity"). The core asks
   `effective_node` again at the commit: with `send` in the answer it broadcasts through that public
   node, and its result adds `via: node|public` and `sendHost`
   ([doCommit/commitThrough L817-904](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L817-L904)).
   An error starting `public node <host:port>:` or `waiting_for_tor:` means nothing was sent.
4. `cancel_send(sN)` while `preparing`/`previewed`; a `previewed` send older than **120 s** becomes
   `failed: "preview expired"`. Records are never pruned (`list_sends` grows).
States: `preparing | previewed | committing | sent | failed | cancelled | unknown`.

**History.** `history()` → `{ok, rows:[…]}` newest first (pending/height-0 on top). Row:
`txid, direction ("in"|"out"), amount, amountXmr, fee, feeXmr, height, confirmations, timestamp,
pending, failed, unlockTime, account, paymentId, description, subaddrIndex, coinbase, destinations`.
`subaddrIndex` is a **comma-joined string** (e.g. `"3"` or `"1,4"`); `destinations` is filled only
for outgoing transfers ([model.rs L142-176](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/model.rs#L142-L176),
[core L1026-1064](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L1026-L1064)).

**Secrets.** `reveal_seed(password)` → `{ok, seed}` (fails "this wallet has no seed" for key
restores); `reveal_view_key(password)` → `{ok, viewKey, address}`; `change_password(old, new)` → job.
All custodian.

**View-only wallets.** `restore_from_keys` without `spendKey`. `create_transaction` refuses "view-only
wallet cannot spend". There is no export-outputs / import-key-images / unsigned-tx API, so no
cold-signing workflow.

**Where the wallet connects.** Node record per network (`monero_node_module.set_node_config(network,
json)`, or backend `set_node_config(json)` for the active network, custodian, refused while a
wallet is open): `{url, onionUrl?, username?, password?, proxy?, timeoutSecs?(8), trusted?, mode?:
"remote"|"local", own?, reachThroughTor?(true), source?}`; a full replace, so omit `mode` ⇒ remote
([node.rs L57-96, L283-318](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L57-L318)).
`proxy` is which Tor: empty or `tor` for `tor_module`, else your own `socks5h://host:port`.
`source: "default"` asks for the module's own seeded/picked node and ignores the address fields.
`proxyRequired` is read only to migrate an old record. `effective_node(network)` → `{url, proxy?,
proxyRequired, trusted, torUse, route, torReady?, catchUp?: {url}, localSends?, send?: {url, proxy}}`
([L543-596](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L543-L596)).
In local mode it returns monerod_module's `http://127.0.0.1:<rpcBindPort>`, trusted, unproxied,
and **never falls back to remote**; absent monerod_module fails within 1.5 s; refused on regtest.
The node must be **started before** the wallet opens (`monerod_ui`, or `monerod_module.start(network)`);
wallet2 binds its daemon at init. With your own node, `set_local_sends(via)` (custodian, refused
while a wallet is open) picks `servers` or `node` (§4). `local_node()` says whether local mode can
be offered; `node_health()` → `{reachable, height, targetHeight, synced, restricted, rttMs, mode,
route, torUse, torUseChosen, url?, catchUp?, tor?, local?, operator?, pick?, sends?}`. A Tor route is
not dialled for health while Tor is not ready, and a health poll alone does not start Tor until the
network's choice is made or a wallet has asked for Tor
([remote_health L735-772](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L735-L772)).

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
([QML L147-162, L290-301](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/qml/MoneroWalletView.qml#L147-L301),
[intent error codes](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L158-L181)).
Requires `"uses": [{"intent": "monero.wallet.unlock"}]` (objects, not strings) in the ui_qml
`metadata.json`. Get wallet names from `list_wallets()`. `monero.accounts.manage` (handoff) just
brings wallet management up. The wallet UI provides these on the screens' (QML) intent path;
Basecamp 0.4.0's new `intents_module` path for app backends and core modules sees only its own
providers, so ask from your `ui_qml`, not from your core module
([intents doc L327-350](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L327-L350)).

**Unlocking yourself (custodian).** Requires enrolment (§4) and passes the password as a plain
string arg your UI → your module → backend → core, across process boundaries for out-of-process
modules; never log call args (Basecamp captures module stdout/stderr into `logs/`). Custodian also
grants `reveal_seed`, node reconfiguration and "Use Tor for", far more than a payments feature needs.

**(a) Addresses.** Check `wallet_status()` (`state` ∈ `ready|syncing`, `network` is what you
expect, `watchOnly`). Then `receive_info(0)` for the primary/subaddresses, or
`create_subaddress(0, label)` → `{index, address}` to mint one per payment request (ungated).
`receive_info` now gives up after 750 ms behind a build and answers an empty `address` and list;
`create_subaddress` still waits for the wallet lock, up to ~15 s behind a build
([core L984-1012](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L984-L1012)).

**(b) Build and send.** `prepare_send` → wait for `previewed` (poll `send_status` every ~0.7 s or
subscribe `send_status_changed`) → somebody with the approver role calls `confirm_send`. Expect
`code:"waiting_for_tor"` from `prepare_send` after every open in `identifying` until the catch-up
ends, and whenever Tor is not ready; watch `wallet_status().waitingForTor` rather than retrying
blindly. **There is no human review for a send another module prepares in the default
configuration:** the GUI is the only approver and only tracks the `requestId` it created itself
([ui backend L383-408](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/src/monero_wallet_ui_backend.cpp#L383-L408)),
and no intent exists for "review and send". A third-party preview therefore sits unseen, blocks
every other send (including the user's), and expires after 120 s. Options:
1. Enrol yourself as approver and **draw the review yourself** (destination, amountXmr, feeXmr,
   totalXmr), calling `confirm_send` only on the user's click. Restate the GUI so it keeps its roles:
   `configure('{"approvers":["monero_wallet_ui","<you>"],"custodians":["monero_wallet_ui"]}')`
   (in-memory only; use `roles.json` to persist). Then you can also confirm the GUI's previews.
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
([L331-512](https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L331-L512)).
Core events are camelCase (`walletStateChanged`, `jobFinished`). Keep a polling backstop: UI
plugins report subscriptions refused when armed before the registry handshake settles.

**Timeouts.** lp default deadline 20 s. Core reads wait ≤750 ms then answer busy/empty
([L92-95](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L92-L95));
build ≈15 s; open against a remote node ≈2.6 s, plus up to 14 s on mainnet's seeded node while
the node module checks it; first scan minutes (hours over Tor); node RPC timeout 8 s direct, at
least 15 s over Tor; `tor_module.status()` budget 1 s, asked every 2 s until ready and every 30 s
after; catch-up give-up 90 s; the core re-asks `effective_node` every 60 s on Tor; local-node
lookups 1.5 s; preview TTL 120 s; the backend fails a job after ~5 s of an unreachable engine (a
commit becomes `unknown`).

**metadata.json.** Core module: `"dependencies": [{"name": "monero_wallet_backend", "version": "~0.2.0"}]`
(pulls core, node and `tor_module`; see [guides/calling-official-modules.md](../guides/calling-official-modules.md)).
`~0.1.0` no longer loads beside the 0.2.0 backend (§2). Add `monero_wallet_core_module` /
`monero_node_module` only if you call them directly (required under `--access-policy enforce`).
The backend does **not** pull `monero_wallet_ui`; without it the default roles name an absent
module, nobody can open a wallet or approve until `configure`, and nobody is asked to choose "Use
Tor for" (the default applies). ui_qml: `"uses": [{"intent": "monero.wallet.unlock"}]`.

**Shared session.** One open wallet per device instance, shared with the GUI: the user closing or
switching wallets ends your session, and you see what they opened (check `wallet` and `network`).
While any wallet is open, "Use Tor for" and `localSends` are locked on every network.

## 7. Configuration & persistence

- **Networks:** wallet side `mainnet|stagenet|testnet|regtest` (regtest uses mainnet address
  rules); monerod_module `mainnet|stagenet|testnet` only. Backend active network persisted in
  `settings.json` (`{"activeNetwork"}`), default stagenet.
- **Default nodes** (`url` direct over TLS, `onionUrl` over Tor; seeded per-field-if-absent by
  `init_defaults`, which the backend triggers when the node registry is `unconfigured`): mainnet
  `https://xmr-node.cakewallet.com:18081` + plowsof's onion `:18089`; stagenet and testnet
  `https://node.sethforprivacy.com:38089` / `:28089` + plowsof's onions; regtest
  `http://127.0.0.1:18081` (trusted, no onion)
  ([node.rs L979-997](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/node.rs#L979-L997)).
  Records seeded on 0.1.x's plain-http `*.monerodevs.org` defaults move to these on load; a node
  you set is left alone.
- **Mainnet pick** ([README L74-108](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/README.md#L74-L108),
  [pick.rs](https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/pick.rs#L20-L30)):
  a seeded mainnet record moves among Cake Wallet, Seth For Privacy and plowsof by health, checked
  in `effective_node` (≤14 s), only for the half about to be dialled. The stored node is asked
  alone and kept while it passes; only when it fails are the other two asked (directly, from your
  IP, for the direct half; all three at once over Tor for the onion half). The two halves are
  always kept on different operators. Records you set, and local mode, are never probed or moved.
  Stagenet, testnet and regtest have one listed pair and are not picked.
- **"Use Tor for" store:** `monero_tor.json` beside `monero_nodes.json`,
  `{networks: {<network>: {torUse, torUseChosen, existing, localSends?}}}`. A fresh install is
  `identifying`, not chosen. A 0.1.x install keeps its routing on first load: a saved proxy (or
  `proxyRequired`) becomes `all` with that proxy as your own Tor, none becomes `none`, both
  `existing: true` and not chosen, so the GUI asks again.
- **Which Tor:** empty / `tor` = `tor_module`'s SOCKS port as its `status()` reports it
  (`127.0.0.1:9250` unless taken or changed; the user can turn it off in the Tor app); else your own
  `socks5h://host:port` (`socks5://` is stored as `socks5h://`), which is used as is and never
  starts `tor_module`. The core hands wallet2 the proxy as `host:port`.
- **Trusted daemon:** set only on a direct route when the config says `trusted` **and** the URL is
  loopback; never on a catch-up, Tor or public-send route.
- **Auth:** node module supports none or HTTP Basic; monerod `--rpc-login` (Digest) errors.
- **monerod_module config** (`configure(network, {…})` merges; unknown keys and wrong types
  refused; applies on the next `start()`): `dataDir` (`<instance>/chain`), `rpcBindPort`
  18081/38081/28081, `p2pBindPort` 18080/38080/28080, `pruneBlockchain` (true on mainnet, ~60 GB vs
  ~250 GB), `outPeers/inPeers/limitRateUp/limitRateDown` (-1 = monerod default), `noIgd` true
  (still passed as `--no-igd`; Monero removed UPnP in v0.18.5.0, so it should do nothing,
  inferred), `offline` false, `logLevel` 0, `proxy` (all P2P through a SOCKS proxy), `txProxy`
  (true on mainnet, refused elsewhere: `--tx-proxy=tor,<Tor's SOCKS port>,10`, passed even while
  Tor is down, at `127.0.0.1:9250` when `tor_module` gives no port; the node restarts itself when
  Tor's port moves). RPC always binds `127.0.0.1`; `--no-zmq --check-updates=disabled`; one node
  at a time ([monerod_settings.cpp L54-132](https://github.com/logos-co/logos-monerod-module/blob/b921a3f9f000db15cdb37209de27f1e15e5a0639/src/monerod_settings.cpp#L54-L132)).
  `status()` adds `tipAgeSecs` (monerod's `synchronized` stays true with zero peers) and
  `txProxy`, `txProxySocks`, `txProxyPeers`, `txProxyWaiting`, `txProxyReason`, `txProxyRestart`.
- **Files** (each under that module's instance persistence path, inside Basecamp's
  `module_data/`, `~/.local/share/Logos/LogosBasecamp[Dev]/module_data/…` on Linux; exact subpath
  unverified): core `wallets/<name>`, `<name>.keys`, `<name>.address.txt`; backend `wallets.json`
  (registry, never secrets), `settings.json`, optional `roles.json`; node `monero_nodes.json`
  (includes RPC password), `monero_tor.json`, optional `callers.json`; monerod `monerod.json`,
  `chain/`, `monerod-<network>.log`, `unload.log`.
- **Build:** logos-monero-nix builds Monero v0.18.5.4 (`85f036ba`) with monero_c `v0.18.5.3-RC1`'s 21
  patches replayed (monero_c has no 5.4 tag; the patches touch none of the changed files) once into
  `libmonero_wallet2_api_c` (wallet) and `libmonerod_c` (daemon, C ABI in
  [shim/monerod_c.h](https://github.com/logos-co/logos-monero-nix/blob/f8aa90321fdd13170c9ab8c493e90839d14c34b4/shim/monerod_c.h#L31-L46))
  ([monero-src.nix L1-21](https://github.com/logos-co/logos-monero-nix/blob/f8aa90321fdd13170c9ab8c493e90839d14c34b4/nix/monero-src.nix#L1-L21));
  consensus code is asserted vanilla
  ([README L1-33](https://github.com/logos-co/logos-monero-nix/blob/f8aa90321fdd13170c9ab8c493e90839d14c34b4/README.md#L1-L33)).
  The core's `libraryVersion` still reads `0.18.5.3-RC1`: it names the monero_c patch set, not the
  Monero version. v0.18.5.4 adds the root KSK-2024 DNSSEC trust anchor, needed for the daemon's DNS
  checkpoint lookups.
- **Platforms:** every package ships darwin-arm64, linux-amd64, linux-arm64 and windows-x86_64
  (unchanged from 0.1.1); no Intel macOS package, although logos-monero-nix builds that target.

## 8. Gotchas and open questions

- **Not installable on Basecamp 0.4.2 yet.** All seven packages are unsigned 0.2.0 releases, and so is
  `tor_module` 0.2.0, which the node module requires. 0.4.2 installs a package under a Logos name only if Logos signed
  it, so none of them installs there; on 0.4.1 they install after the unsigned warning. On 2026-12-10
  the catalog queued signed 0.2.1 releases of all seven and of `tor_module`/`tor_ui`
  ([#169](https://github.com/logos-co/logos-modules-release/pull/169)); they are not in the 2026-12-11 index. Read from the index and source,
  **not run**; see [platform.md](platform.md).
- **Role gate is not a security boundary** against co-loaded modules (§4): the core is ungated,
  `configure` is ungated, `set_node_config` on the node module is ungated, `txHandle`s are
  sequential and receipt-free. Treat "a module that can reach `monero_wallet_core_module` while a
  wallet is open can spend it" as the threat model until upstream closes this.
- **No approval path for third-party sends** in the GUI; a prepared-but-unapproved send blocks
  every other send for up to 120 s. Any named module can `cancel_send` anyone's send.
- The approver can confirm **any** previewed send; previews are not bound to their requester and
  `send_status` does not say who requested it.
- **Sends wait for Tor.** In `identifying`, every open starts with a direct catch-up, and
  `prepare_send` answers `waiting_for_tor` until it ends; in `all`, until Tor is ready. With your
  own node and `servers`, the backend's pre-check passes (the route is direct), so a send can be
  built, previewed and confirmed and only then fail `waiting_for_tor:` at the commit when Tor is not
  ready; nothing is broadcast, and the send must be prepared again (from reading).
- With `servers`, the payment reaches your node only through the network. wallet2 marks it failed
  and frees its inputs if your node has not seen it 500 s after the send
  ([core README L114-116](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/README.md#L114-L116)).
- With `node` and `txProxy`, a payment the node cannot get to a Tor peer stays in its pool,
  reported as sent and shown pending, for up to 3 days; turning `txProxy` off sends it over the
  clearnet from your IP at the node's next start.
- Wallet2 binds its daemon at init: configure and reach the node **before** opening; node and
  "Use Tor for" changes are refused while a wallet is open; a wallet opened against a dead endpoint
  stays disconnected (the core doctest notes this).
- From reading (untested): on Tor, the core re-binds only when the node module hands back a
  different onion URL, not a different SOCKS port, so moving `tor_module`'s SOCKS port leaves an
  open wallet disconnected until it is reopened
  ([tick L480-510](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L480-L510)).
  `monerod_module` does follow a moved port.
- From reading (untested): the core calls `MONERO_Wallet_init` with an empty daemon username and
  password ([L668](https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L668)),
  although `effective_node` now returns the stored login and the Node sheet offers one for your own
  node at an address. A node that requires a login answers the node module's checks but probably
  not wallet2.
- A 0.1.1 record whose saved proxy was `http://` or `https://` (accepted then) is no longer a valid
  "own Tor" (`socks5h://` only), so that network refuses to open until the proxy is changed
  (inferred from `normalize_proxy`).
- From reading: an unlock requested through `monero.wallet.unlock` opens the password sheet even
  while the Node sheet has not been saved for that network (its Open button is not gated by the
  node-first check, [QML L1333-1337](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/qml/MoneroWalletView.qml#L1333-L1337)),
  so the wallet opens under the default route.
- `balances` = `"0"` with no wallet open; `""`/`busy` during builds. Never read busy as zero.
- `restoreHeight` must be a number; numbers in `priority`/`accountIndex`, strings for amounts.
- Default network is **stagenet**; mainnet requires a custodian `set_active_network("mainnet")`.
- `balance_changed` covers account 0 only; no account creation API; no sweep-all, multisig,
  tx proofs, integrated addresses or address book (per CLI README). Core accepts a `paymentId` on
  `create_transaction` but the backend's `prepare_send` does not forward it.
- `logosctl` daemon publishes every method reply on the module's channel: a `reveal_seed` reply is
  the seed; watch `monero_wallet_cli` only with `--event prompt`
  ([CLI README L99-101](https://github.com/logos-co/logos-monero-wallet-cli/blob/f1ea8a4825a3bd28e15750d5af7739e1205b6a61/README.md#L99-L101)).
- The "no secret in a `.rep` PROP" rule for `monero_wallet_ui` is agreed but **not enforced** yet
  ([README L28-33](https://github.com/logos-co/logos-monero-wallet-ui/blob/c90c10293153e33de183d76e1604e8cb86bb892e/README.md#L28-L33)).
- Core doc comments under-document `history()` (it also returns `coinbase`, `description`,
  `subaddrIndex`, `destinations`, `account`) and `subaddresses()` (also `label`).
- `monerod_module.rpcEndpoint(network)` returns the configured loopback URL whether or not the
  node is running that network; `node_health` / `local_node` tell you if it actually answers.
- Open: mempool visibility of incoming transfers in `history`; whether the `originModule` string
  passed to `lp_client_create` is checked against the caller's token (identity is host-pushed per
  token per logos-cpp-sdk `logos_caller.h`, but this was not traced end to end); the exact
  `module_data/` subpath per module instance; whether monero_c's wallet patches change wallet2's
  SSL autodetect.
