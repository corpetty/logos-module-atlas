# Zcash wallet stack

**Pinned at:** Basecamp 0.3.2 (`f2fae63`); zcash_node_module 0.2.0 (`0e0d6b7`), zcash_wallet_backend 0.2.0 (`d49db93`), zcash_wallet_cli 0.2.0 (`c211533`), zcash_wallet_core_module 0.2.0 (`75d8218`), zcash_wallet_ui 0.2.0 (`908ba4c`), zebrad_module 0.2.0 (`ab43ad3`), zebrad_ui 0.2.0 (`3b4f4e9`).

These are seven catalog packages, and none is bundled in Basecamp 0.3.2. All are `0.2.0`, the
only version in the catalog, and all were published to the default catalog on 2026-11-28
(logos-modules-release `89362e3`). Every package ships darwin-arm64, linux-amd64, linux-arm64
and windows-x86_64. The core and the node module also depend on `tor_module` 0.2.0, published
the same day and documented in [platform.md](platform.md); this page covers it only as far as
Zcash uses it. This page was written against the commits in `registry.json`:

| catalog name | repo @ pinned commit |
|---|---|
| `zcash_wallet_core_module` | [logos-zcash-wallet-core-module@75d8218](https://github.com/logos-co/logos-zcash-wallet-core-module/tree/75d8218d3d7778992bcd54eae42cef0961f55b98) |
| `zcash_wallet_backend` | [logos-zcash-wallet-backend@d49db93](https://github.com/logos-co/logos-zcash-wallet-backend/tree/d49db93bf6c9379e0cad0b067e8dea930e621519) |
| `zcash_node_module` | [logos-zcash-node-module@0e0d6b7](https://github.com/logos-co/logos-zcash-node-module/tree/0e0d6b7c27177efc557944f222d800b954652565) |
| `zebrad_module` | [logos-zebrad-module@ab43ad3](https://github.com/logos-co/logos-zebrad-module/tree/ab43ad345ea9d89ceb08750f46621389262eb508) |
| `zebrad_ui` | [logos-zebrad-ui@3b4f4e9](https://github.com/logos-co/logos-zebrad-ui/tree/3b4f4e948b17065bd6576726cb71a18061e906e2) |
| `zcash_wallet_ui` | [logos-zcash-wallet-ui@908ba4c](https://github.com/logos-co/logos-zcash-wallet-ui/tree/908ba4ca75340105c19906836aca126e81fc3c9e) |
| `zcash_wallet_cli` | [logos-zcash-wallet-cli@c211533](https://github.com/logos-co/logos-zcash-wallet-cli/tree/c211533df4eefc812caf4d534399566f9bc6d12c) |
| `tor_module` (dependency) | [logos-tor-module@8a2ff25](https://github.com/logos-co/logos-tor-module/tree/8a2ff25e6229293431293d31ed50b3f3bc1dfebc) |
| (build input) | [logos-zebra-nix@fce5335](https://github.com/logos-co/logos-zebra-nix/tree/fce53354081bf026dbab0f300a61a9719014b6c1), pinned by `zebrad_module`'s `flake.lock`: Zebra v7.1.0 patched into `libzebrad_c` |
| (crates) | `zcash_client_backend =0.25.0`, `zcash_client_sqlite =0.23.0`, `zcash_pool_migration =0.2.0` ([core Cargo.toml L14-29](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/Cargo.toml#L14-L29)) |

## 1. Design in one paragraph

`zcash_wallet_core_module` (Rust) is a light client built on librustzcash's NU7 crates. It is the
only module that holds key material: a 24-word phrase and a random database key, each sealed with
age's scrypt recipient under the wallet password, and a SQLCipher wallet database and block cache.
It **answers only `zcash_wallet_backend`**
([README L3-20](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L3-L20)).
It syncs compact blocks from lightwalletd servers on a fixed download grid, through Tor as the
routes say: the Tor that comes with Logos (`tor_module`, reached over IPC) or the user's own. Under
the default "Use Tor for" setting, `identifying`, lookups, sends and health checks take Tor while
block downloads and tip polls go direct (§7). `zcash_wallet_backend` (Rust) is
the coordinator every surface uses. It holds the custodian and approver roles, tracks engine jobs
and sends, relays events, and hands the core the routes it gets from `zcash_node_module`
([README](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/README.md#L1-L26)).
`zcash_node_module` (Rust) owns the per-network server list, the proxy, "Use Tor for" and the
chain source, and answers a route table per call class. It fails closed: with no proxy, only
servers on the user's own network and those the user set to skip Tor keep a route.
`zebrad_module` (C++) runs Zebra in-process and
serves its lightwalletd service over IPC instead of a port. Two surfaces sit on the backend:
`zcash_wallet_ui` (GUI, which holds both roles by default) and `zcash_wallet_cli` (a headless relay
for `logosctl`). **A send is built without keys and signed only at approval:**
`approve_send(requestId, password)` decrypts the phrase, proves, signs and broadcasts
([send.rs L1-2](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L1-L2)).
Zcash does **not** sign through `signer_manager_module`, `keystore_module` or Keycard. None of the
seven declares them, and the core derives the spending key from its own sealed phrase
([send.rs L340-382](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L340-L382)).

## 2. Modules

| module | type / interface | role | holds key material? | depends on (metadata.json) |
|---|---|---|---|---|
| `zcash_wallet_core_module` | core / cdylib (Rust) | librustzcash engine: jobs, sync, proposals, signing, migration, phrase and viewing-key reveal | **Yes**: `seed.age` and `dbkey.age` on disk, sealed under the password; the DB key in memory while a wallet is open; the phrase only while signing or revealing | `tor_module ~0.2.0`; optional `zebrad_module ~0.2.0` |
| `zcash_wallet_backend` | core / cdylib (Rust) | roles, job and send tracking, events, route hand-off | No (passwords pass through as call args, zeroized, never cached) | `zcash_wallet_core_module ~0.2.0`, `zcash_node_module ~0.2.0` |
| `zcash_node_module` | core / cdylib (Rust) | lightwalletd servers per network, proxy, Use Tor for, chain source, route table, health checks | No | `tor_module ~0.2.0`; optional `zebrad_module ~0.2.0` |
| `zebrad_module` | core / universal (C++) | Zebra v7.1.0 in-process via `libzebrad_c`; `grpc()` and `rpc()` over IPC | No (the JSON-RPC cookie exists only if the user exposes that port) | none |
| `zebrad_ui` | ui_qml | local node manager; provides `zcash.node.configure` (handoff) | No | `zebrad_module ~0.2.0` |
| `zcash_wallet_ui` | ui_qml | the wallet GUI; default custodian and approver; provides `zcash.wallet.unlock` and `zcash.accounts.manage`; uses `zcash.node.configure` and `tor.manage` | No (password as a SLOT argument; phrase and viewing key as SLOT returns) | `zcash_wallet_backend ~0.2.0` |
| `zcash_wallet_cli` | core / cdylib (Rust) | headless relay of backend methods for `logosctl` | No (secrets via `@file`, scrubbed after use) | `zcash_wallet_backend ~0.2.0` |

Canonical contracts: `modules/<name>/<name>.lidl`. The derived `.lidl` of the four Rust modules
prints `depends []` even though `metadata.json` declares dependencies, as on Monero. `zebrad_ui`
and `zcash_wallet_ui` have no contract; their `.rep` is under `modules/<name>/interface.rep`.

## 3. Dependencies and call direction

```mermaid
flowchart LR
  WUI["zcash_wallet_ui (ui_qml)<br/>default custodian + approver"] -->|lp calls| BE["zcash_wallet_backend<br/>roles, jobs, sends"]
  CLI["zcash_wallet_cli (core)"] -->|lp calls| BE
  X["third-party module"] -->|"prepare_send, reads"| BE
  X -.->|"refused: not authorized"| CORE
  BE --> CORE["zcash_wallet_core_module<br/>librustzcash + SQLCipher<br/>SEALED PHRASE + DB KEY"]
  BE --> NODE["zcash_node_module<br/>servers, proxy, Use Tor for"]
  CORE ==>|"gRPC as HTTP/2 requests over IPC"| TOR["tor_module (Arti)"]
  CORE ==>|"or socks5h: the user's own Tor"| UTOR[("user's Tor")]
  TOR ==> LWD[("lightwalletd servers<br/>default: zec.rocks + Stardust")]
  UTOR ==> LWD
  CORE ==>|"direct: LAN servers, skip-Tor servers,<br/>sync + tip in identifying mode"| LWD
  NODE ==>|"health checks"| TOR
  CORE -.->|"optional: grpc() over IPC"| ZB["zebrad_module<br/>Zebra in-process"]
  NODE -.->|"optional: status(), 1.5 s budget"| ZB
  ZB ==>|"P2P, no Tor"| PEERS[("Zcash peers")]
  ZUI["zebrad_ui (ui_qml)"] --> ZB
  WUI -.->|"intent zcash.node.configure"| ZUI
  WUI -.->|"intent tor.manage"| TUI["tor_ui"]
```

The core never calls the node module. The backend reads `route_table(network)` when it starts an
open, create or restore job and passes the routes in the job's params; the open wallet keeps them
until it closes
([backend glue.rs L249-273](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L249-L273)).
The local node's absence costs the node module 1.5 s per check
([node glue.rs L327-343](https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/glue.rs#L327-L343)).

## 4. Trust boundaries

**Who holds secrets.** The password is typed into `zcash_wallet_ui` (or a CLI `@file`) and passed
as a plain string argument UI → backend → core, **as on Monero**. The backend wraps it in
`Zeroizing` and nulls it out of the job params once the core has them; it never stores it
([glue.rs L249-273](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L249-L273)).
In the core, the phrase and the 32-byte database key are each sealed with age's scrypt
recipient (about 1 s of work per attempt) in `seed.age` and `dbkey.age`
([keys.rs L1-5, L68-81](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/keys.rs#L1-L81)).
Opening a wallet unseals only the DB key. The phrase is unsealed only to sign a send, to sign a
migration, for `reveal_seed`, or for a database migration that needs it, and it is dropped
afterwards
([engine.rs L559-618](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L559-L618),
[wallet.rs L165-192](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/wallet.rs#L165-L192)).
The phrase and the Unified Full Viewing Key leave only through `reveal_seed(password)` and
`export_viewing_key(password)`, which re-check the password. No method returns a spending key.
The core's files carry no explicit chmod: none was found in any of the Rust modules, so they get
the process umask (from reading).

**Caller identity.** Unlike Monero, **the core, the node module and the backend each check their
caller** through `logos_rust_sdk::current_caller()`:
- The **core** admits only `Module("zcash_wallet_backend")`. Anything else, the host anchor
  included, gets `{"ok":false,"error":"not authorized"}`. A `callers.json` in its instance
  directory can widen this for tests; an unreadable file admits nobody
  ([gate.rs L1-49](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/gate.rs#L1-L49),
  [glue.rs L82-111](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/glue.rs#L82-L111)).
- The **node module** leaves reads (`servers`, `server_health`, `local_node`, `tor_use`) open.
  `route_table` takes the backend or the core, and every mutation takes the backend only. Its
  `callers.json` widens this for tests
  ([gate.rs L1-57](https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/gate.rs#L1-L57),
  [glue.rs L111-171](https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/glue.rs#L111-L171)).
- The **backend** gives a role or a send only to a plain, non-empty `Module(name)`. The host
  anchor (`logosctl call`), `Unknown`, `Derived` and `Operator` callers are refused
  ([gate.rs L17-38, L124-180](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/gate.rs#L17-L180)).
- `zebrad_module` and `zcash_wallet_cli` check no caller (see the list of what a co-loaded module
  can do, below).

**Backend role gate** ([README L7-26](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/README.md#L7-L26),
[gate.rs L128-180](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/gate.rs#L128-L180)):

| gate | methods | default holders |
|---|---|---|
| custodian | `configure`, `open_wallet`, `create_wallet`, `restore_wallet`, `change_password`, `reveal_seed`, `export_viewing_key`, `set_active_network`, `set_servers`, `apply_preset`, `set_proxy`, `clear_suspect`, `watch_servers`, `set_local_node`, `set_chain_source`, `set_own_server`, `set_local_sends`, `set_tor_use` | `["zcash_wallet_ui"]` |
| approver | `approve_send`, `approve_migration` (both also need the wallet password) | `["zcash_wallet_ui"]` |
| either role | `close_wallet`, `new_address`, `prepare_shielding`, `prepare_migration`, `pause_migration`, `resume_migration`, `cancel_migration` | — |
| any named module | `prepare_send`; `cancel_send` for its own request (an approver may cancel any) | — |
| ungated | `caller_identity`, `list_networks`, `list_wallets`, `job_status`, `wallet_status`, `sync_status`, `balances`, `receive_info`, `address_valid`, `history`, `servers`, `server_health`, `local_node`, `tor_use`, `send_status`, `list_sends`, `migration_status` | — |

Refusals are exactly `{"ok":false,"error":"not authorized"}`. **Nothing ungated spends, exports
the phrase or viewing key, or repoints servers.** The one ungated write is that `receive_info`
creates the account's first shielded-only address if none exists yet.

**`configure` is custodian-only, total, and saved.** It replaces both roles at once; a role the
document does not name is held by nobody. Unknown keys (`"custodian"` for `"custodians"`) and
non-objects are refused, and the roles in force stay. Each holder may be a string or an array.
The new roles are written to `roles.json` in the backend's instance directory before they take
effect, and that file is read once at load: absent means the defaults, unreadable means both
roles empty
([gate.rs L91-117](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/gate.rs#L91-L117),
[glue.rs L519-537, L903-906](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L519-L537)).
To enrol a module before any custodian can call `configure`, write `roles.json` by hand before
the backend loads
([README L18-24](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/README.md#L18-L24)).

**Receipts and ids.** Core jobs return `{jobId:"jN", receipt:<32 hex>}`; the receipt is compared
in constant time and gates that job's status, result, ack and cancel. Finished jobs nobody
acknowledges are dropped after 600 s
([jobs.rs L11-12, L55-86](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/jobs.rs#L11-L86)).
The backend hides core receipts and exposes its own sequential `bN` job ids and `sN` send ids,
which **anyone can read** through `job_status` and `send_status`. Proposal ids (`pN`) and
migration plan ids (`mN`) are sequential too, but only the backend can reach the core, so they
are not the bypass that Monero's `txHandle` is.

**Inter-module access.** Basecamp's `--access-policy` is **off by default**: any loaded module may
call any other. With `enforce`, a module may call only what its `metadata.json` declares
([Basecamp README L212-258](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/README.md#L212-L258)).
The core's and node module's own gates hold either way.

**What a malicious or buggy loaded module can do today** (default policy, or `enforce` with the
module it calls declared):
- **Read the whole wallet** through the backend's ungated reads: balances per pool and per
  transparent address, the full history with memos and the addresses the wallet paid, the current
  receive addresses, wallet names, `list_sends` and every send's preview (recipients, amounts,
  memos), and job results (wallet name, network, birthday, account UUID, migration previews).
  For a privacy coin this is the main exposure.
- Occupy the **single send slot** with `prepare_send`, again and again, and put a review in front
  of the user that reads "Requested by <its module name>" (§6b). That label is the module name the
  host attests, but the user still has to judge it.
- Drive **`zebrad_module`, which has no caller check**: `stop`/`start` the node, `configure` it to
  expose Zebra's unauthenticated lightwalletd port on any address, move its `cacheDir`, relay
  `sendrawtransaction`, read its log
  ([README L113-128](https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md#L113-L128),
  [impl.cpp L231-261](https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/src/zebrad_module_impl.cpp#L231-L261)).
- Use **`zcash_wallet_cli` once it is enrolled** as a confused deputy. The CLI relays for whoever
  calls it, with no caller check
  ([glue.rs L74-110](https://github.com/logos-co/logos-zcash-wallet-cli/blob/c211533df4eefc812caf4d534399566f9bc6d12c/rust-lib/src/glue.rs#L74-L110)).
  Without the password that still covers `set_active_network`, `set_servers`, `apply_preset`,
  `set_proxy`, `clear_suspect`, `set_local_node`, `set_tor_use` (no wallet open),
  `close_wallet`, `address_new`, `prepare_shielding`, the migration controls, and, as approver,
  `cancel_send` on anyone's send. It cannot reach
  `configure`, `set_chain_source`, `set_own_server`, `set_local_sends` or `watch_servers`, which
  the CLI does not relay.
- Guess the password through `approve_send` or `reveal_seed`, but only while it holds the
  approver or custodian role (or through an enrolled CLI), at roughly one scrypt per guess. No
  attempt limit was found.

It **cannot** call the core, mutate the node module's settings directly, or sign, broadcast, or
reveal the phrase or viewing key without both a role and the wallet password. Compared with
Monero, where a co-loaded module can spend from an open wallet through the core, the password is
the real boundary here.

## 5. Flows (backend API unless noted)

All backend methods take and return **JSON strings**: `{ "ok": true, … }` or
`{ "ok": false, "error" }`. Amounts are **JSON numbers in zatoshis** (1 ZEC = 100,000,000), not
strings. The GUI converts decimal ZEC itself. Full signatures:
[`zcash_wallet_backend.lidl`](../modules/zcash_wallet_backend/zcash_wallet_backend.lidl) and
[glue.rs L20-125](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L20-L125).

**Networks.** `list_networks()` → `{ok, networks:["mainnet","testnet"], active}`, plus `regtest`
when a `regtest.json` sits in the instance directory (test harnesses). The active network
**defaults to `mainnet`** (Monero's defaults to stagenet) and is saved in `settings.json`
([glue.rs L159-169, L550-566](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L159-L566)).
`set_active_network(n)` is custodian-only and refused while a wallet is open.

**First use of a network.** While the node module's `torUseChosen` is false for the active
network, the GUI holds back Create, Restore and Open until the user saves a "Use Tor for" choice
in its Node sheet. An unlock another app asked for waits for that too
([UI README L31-39](https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/README.md#L31-L39)).
The backend does not enforce this, so a headless custodian opens with the default, `identifying`
(§7).

**Create / restore / open** (custodian; each returns `{ok, jobId:"bN"}`; poll `job_status`):
- `create_wallet(name, password)`: a new 24-word phrase, which the reply does **not** return; back
  it up with `reveal_seed`. The birthday is a grid height at least 100 blocks below the tip, so
  every new wallet of that hour asks for the same tree state.
- `restore_wallet('{"name","password","phrase":"<24 words>","birthdayHeight":<number>}')`: only
  24 English words are accepted, and `birthdayHeight` is required. A restore starts from a bundled
  checkpoint (every 10,000 blocks), so no server learns the birthday
  ([core README L61-63](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L61-L63),
  [engine.rs L432-457](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L432-L457)).
- `open_wallet(name, password)`. The result of all three is `{name, network, birthdayHeight,
  accountUuid}`, and a created or restored wallet is left open.
- Names use letters, digits, `-` and `_`, at most 64. The core holds **one open wallet**, and
  opening one **closes whatever was open first**. The backend does not refuse this
  ([engine.rs L464-510](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L464-L510)).
- `close_wallet()` (either role) → job. `change_password(old, new)` (custodian, open wallet)
  re-seals the two small files and does not re-key the database.
- `list_wallets()` → `{ok, wallets:[{name, network, accountUuid, birthdayHeight, createdAt}]}` on
  the active network.

**Status.** `wallet_status()` → `{ok, open, name?, network?, accountUuid?, birthdayHeight?}`.
`sync_status()` → `{ok, sync:{state, tip, birthday, fullyScanned, blocksFetched, blocksScanned,
outputsScanned, downloadsInFlight, detailsPending, etaSecs, blocksLeft, chunksCached, lastError,
crossCheck}}`, where `state` is `connecting`, `downloading`, `scanning` or `synced` (from reading
[sync/driver.rs L100-119, L353-375](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/sync/driver.rs#L100-L375)).
With no wallet open it answers `{ok:false, error:"no wallet is open"}`.

**Balances.** `balances()` → `{ok, ready, chainTip, fullyScanned, pools:{ironwood, sapling,
orchard, transparent}, shielded:{spendable, total}, orchardToMigrate:{spendable, total},
transparentAddresses:[{address, spendable, total, uneconomic}], shieldingThreshold, total}`. Each
pool is `{spendable, pendingChange, pendingSpendability, total, uneconomic}`. `shielded` (what a
send spends) is Ironwood plus Sapling. Orchard, which the code treats as spend-only after NU6.3,
is reported apart as funds to migrate. The reply is `{ok:true, ready:false}` before the first
summary and `{ok:false, …}` with no wallet open. It is never a fake zero
([engine.rs L762-800](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L762-L800)).

**Receive.** `receive_info()` (ungated) → `{ok, unified, transparent}`: the current
**shielded-only** Unified Address and the current transparent address. The transparent one is
the lowest-index address never paid, so it rotates once it receives. `new_address()` (**either
role**) → `{ok, unified}`, a new diversified shielded address
([engine.rs L661-697, L820-835](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L661-L835)).
`address_valid(text)` → `{ok, valid, kind: unified|sapling|transparent|tex, shielded,
receivers?}` or `{ok, valid:false, reason}` on the active network.

**Send** ([backend README L28-41](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/README.md#L28-L41),
[glue.rs L772-849](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L772-L849),
[send.rs](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L45-L324)):
1. `prepare_send('{"recipients":[{"address":"u1…","amount":100000,"memo":"…"}]}')` or
   `prepare_send('{"uri":"zcash:…"}')` (a ZIP 321 request, not both), optionally with
   `"allowMixedPools": true`. Unknown fields are refused, the amount is a non-zero integer, a memo
   (≤512 bytes) goes only to a shielded address, and every address must be for the active
   network. → `{ok, requestId:"sN"}`. **One open send at a time** (`preparing`, `previewed` or
   `signing`); otherwise `"send sN is still open"`.
2. The core builds a proposal **without keys**, spending from one shielded pool at a time,
   Ironwood first, then Sapling, then Orchard. If only a mix of pools can pay, the send fails with
   an error starting `needs_mixed_pools:`; prepare again with `allowMixedPools: true` to give the
   consent ZIP 315 asks for. A proposal waits up to 30 s for the wallet to scan blocks it already
   knows of. `send_status(sN)` → `{ok, requestId, state, requester, preview, result, error,
   ttlSecs}`, where `preview = {recipients:[{address, amount, pool, uneconomic, memo}], fee,
   change:[{pool, amount}], spentFrom, steps, targetHeight, expiryHeight, amountMadePublic,
   network, ttlSecs}`.
3. `approve_send(sN, password)` (approver, state `previewed`, preview younger than **120 s**) →
   `signing`. The core unseals the phrase, checks the Sapling parameters' hashes, proves, signs
   with an explicit expiry (40 blocks out before NU7, 120 after), and broadcasts each transaction
   on a fresh circuit, trying the broadcast servers in order. Within two minutes another
   broadcast server must know the transaction, or it is sent there too
   ([engine.rs L559-611](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L559-L611)).
   The outcome is `sent` (every transaction accepted), `failed` (`result.transactions[]` says
   which server refused what), or `unknown` (the engine stopped answering mid-broadcast).
4. `cancel_send(sN)` works while the send is `preparing` or `previewed`. A preview that waits more
   than 120 s becomes `expired`. Records are never pruned.

States: `preparing | previewed | signing | sent | failed | expired | cancelled | unknown`. From
reading (untested): a wrong password at approval fails the send, so it must be prepared again
([glue.rs L352-383](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L352-L383)).

**Shielding** (either role). `prepare_shielding(taddr)` proposes moving everything at one
transparent address into the shielded pool (Ironwood), never several addresses in one transaction
(ZIP 315). With an empty address it proposes every address above the 0.001 ZEC threshold, one
transaction each. The first goes at approval, and the rest follow 2 to 10 minutes apart on their
own circuits. It is reviewed and approved through `send_status` and `approve_send` like a send,
with `preview.shielding: true` (or a `batch` of previews)
([send.rs L115-161](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L115-L161),
[engine.rs L572-588](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L572-L588)).

**Orchard → Ironwood migration (ZIP 318).** `prepare_migration("private")` (either role) →
`{ok, jobId}`, whose result is `{planId:"mN", preview}`. The preview gives the amounts made
public, fees, schedule, expiry, whether the run would cross NU7, and a `digest`.
`approve_migration(planId, digest, password)` (approver) signs **exactly** that plan, checked by
the digest. Plans live in memory for one hour. After signing, the wallet thread proves and
broadcasts the run on schedule while it is synced and not paused, with no further password. A
step that needs signing again shows as `needsApproval` in `migration_status()`.
`prepare_migration("now")` instead moves every spendable Orchard note in one transaction, making
the whole amount public, and goes through `approve_send`. `pause_migration`, `resume_migration`
and `cancel_migration` need either role
([migration.rs L1-6, L70-140](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/migration.rs#L1-L140)).

**History.** `history(page)` → `{ok, page, pageSize:25, rows}`, newest first, unmined on top. A
row is `{txid, kind: received|sent|shielded|migration, height, pending, expired, expiryHeight,
time, delta, fee, pools, memos, sentToOthers, sentToSelf, shielded, from, to, toSelf,
receivedNotes, amountMadePublic}`. `to` and `toSelf` list `{address, pool, amount}` for outputs
this wallet sent, and `from` lists the transparent addresses a shielding spent
([history.rs L10, L143-164](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/history.rs#L143-L164)).
**A received row does not say which of the wallet's addresses was paid.** The contract's
`history` description omits `sentToOthers`, `sentToSelf`, `shielded`, `from`, `toSelf` and
`receivedNotes`.

**Secrets** (custodian). `reveal_seed(password)` → `{ok, phrase}`.
`export_viewing_key(password)` → `{ok, ufvk}`, the account's Unified Full Viewing Key. Both need a
wallet open and check the password each time
([engine.rs L729-748](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L729-L748)).
There is no view-only restore, no unsigned-transaction export, and no hardware signer.

**Servers, Tor and chain source** (custodian; all act on the active network). These are passed to
the node module. The routes are taken when a wallet opens, so a change reaches the next open.
`set_tor_use` is refused while a wallet is open or opening, as is `set_active_network` while one
is open; the other setters are accepted and wait for the next open
([backend README L50-93](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/README.md#L50-L93)).
- `set_tor_use("all"|"identifying"|"none")`. With `all`, everything goes through Tor except
  servers on the user's network and https servers the user set to skip Tor. With `identifying`
  (the default), `sync` (compact blocks, tree states, subtree roots) and `tip` go **direct**, and
  `details`, `taddr`, `broadcast`, `mempool` and health checks go through Tor. With `none`,
  nothing goes through Tor and onion services are off
  ([node README L29-55](https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L29-L55)).
- `set_proxy('{"proxy":"tor"|"socks5h://host:port"|"direct","proxyRequired"?}')`. `tor` is the
  built-in Tor and the default. Your own Tor must be `socks5h`, because `socks5://` resolves names
  locally and http proxies cannot isolate circuits. An empty proxy leaves no route
  ([proxy.rs L1-76](https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/proxy.rs#L1-L76)).
- `apply_preset("two-operators"|"single"|"custom")`, `set_servers([{id, url, operator, label?,
  enabled?, classes?}])` (https, a v3 onion as `http://`, or a server on the user's network; 1
  or more), and `clear_suspect(id)` (vestigial: nothing marks a server suspect).
- `set_chain_source("public"|"local"|"own")`, `set_local_node(bool)`,
  `set_own_server('{"url","tor","label"?}')` and `set_local_sends("servers"|"node")` (§7).
- `watch_servers(on)` keeps the active network's servers checked for 3 minutes while no wallet is
  open. Reads: `servers()`, `server_health()`, `local_node()`, `tor_use()`.

## 6. Using this stack from a third-party module

This assumes a core module (for example Nim, using `lp_*`) plus a `ui_qml` front end.

**Call target and encoding.** Call `zcash_wallet_backend`. The core and the node module's setters
refuse you. Use `lp_client_create("zcash_wallet_backend", "<your_module>", nil, nil)` and pass
positional args as a JSON array. As with the Monero backend, a `tstr` reply holding JSON arrives
double-encoded, so unwrap the string before parsing it ([monero-wallet.md §6](monero-wallet.md#6-using-this-stack-from-a-third-party-module);
SDK details in [guides/calling-official-modules.md](../guides/calling-official-modules.md)). Example args:
`prepare_send` → `["{\"recipients\":[{\"address\":\"u1…\",\"amount\":100000}]}"]`. Check
identity once with `caller_identity()`. Its code returns `{ok, identity, approvers, custodians}`
(the contract's description also names a `kind` field the code does not set,
[glue.rs L539-543](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L539-L543)).
`prepare_send` needs a plain module identity.

**Unlocking without touching the password (recommended).** From your `ui_qml` side, call
`logos.request("zcash.wallet.unlock", {wallet: "<registry name>"}, cb)`. `zcash_wallet_ui` opens
its password sheet and answers `ok:true` only when *that* wallet ends up open; `data` is `{}`.
Errors: `bad_request` (no name), `"another wallet is already open"`, `"superseded"` (a newer
unlock request), `"a different wallet was opened"`, the open's own error, or `"cancelled"`. With
no wallet app installed you get `unavailable`. If the user has not yet chosen Use Tor for on that
network, the sheet waits for that first
([QML L40-57, L361-373](https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/qml/ZcashWalletView.qml#L40-L373),
[intent error codes](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md#L161-L180)).
Declare `"uses": [{"intent": "zcash.wallet.unlock"}]` (objects, not strings) in the ui_qml
`metadata.json`. Get wallet names from `list_wallets()`. `zcash.accounts.manage` (handoff) only
brings the wallet's management screen up.

**(a) Addresses.** Check `wallet_status()` (`open`, `network`). `receive_info()` gives the current
shielded Unified Address and transparent address with no role. **A fresh address per request
needs a role:** `new_address()` is custodian-or-approver. Even with one, history cannot tell you
which diversified address was paid (§5, History), so matching by address is not possible. Match
by memo or amount instead (see (c)).

**(b) Build and send.** Call `prepare_send`, then poll `send_status(sN)` (the GUI polls every
700 ms) or subscribe to `send_status_changed`. **The GUI reviews third-party sends:** when
`zcash_wallet_ui` is running with a wallet open and no live send on screen, it adopts any send
that reaches `preparing` or `previewed`. It opens its review sheet with **"Requested by
<module>"**, and the user approves with the password. Your module never sees the password
([UI backend.cpp L238-249, L579-586](https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/src/zcash_wallet_ui_backend.cpp#L238-L586),
[QML L2733-2738](https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/qml/ZcashWalletView.qml#L2733-L2738)).
No intent exists for this, and none is needed: the event is the trigger. Unlock first with
`zcash.wallet.unlock`, then prepare. Caveats:
- If the GUI is not running, the preview sits unseen and expires after 120 s, blocking every
  other send meanwhile. Whether Basecamp keeps a closed app's backend subscribed is unverified.
- `needs_mixed_pools:` comes back to you as a failed send, and the GUI tells the user that "the
  app that asked" must allow it. Re-prepare with `"allowMixedPools": true` only after your own
  user agrees.
- Treat `unknown` as possibly broadcast: re-read `history`, and never retry automatically.
- Expect `"send sN is still open"` while the user is mid-send.

Alternatives: enrol your module as approver and draw your own review, which still needs the
wallet password typed into your UI and passed as a plain argument. Or go headless: enrol
`zcash_wallet_cli` and have an operator run
`logosctl call zcash_wallet_cli approve_send sN @password.txt`
([CLI README](https://github.com/logos-co/logos-zcash-wallet-cli/blob/c211533df4eefc812caf4d534399566f9bc6d12c/README.md#L6-L39)).

**(c) Incoming payments.** There is no per-transaction event. Poll `history()` for rows with
`kind:"received"`, and use `height`/`pending` for settlement and `balances().shielded.spendable`
for spendability. Since rows don't name the receiving address, correlate by `memos` (ask the payer
to use a ZIP 321 URI with a memo) or by a unique amount. Use `balance_changed` or
`sync_progress` as a cheap trigger. The core requests no mempool stream at this commit (the
`mempool` call class is routed but no call uses it), so expect shielded receipts only once mined
and scanned (inferred).

**Events** (backend, snake_case; `lp_subscribe` delivers a JSON array of args):
`wallet_state_changed(payload)` (wallet_status shape), `sync_progress(payload)` (the `sync`
object, at most once a second), `balance_changed(payload)` (the balances shape, checked every
2 s), `server_health_changed(payload)` (active network only), `job_finished(job_id, state)`,
`send_status_changed(request_id, state)`, `migration_changed(payload)`. The backend's reactor
runs every 500 ms and fails a job after about 5 s of an unreachable core
([glue.rs L288-350, L443-516](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L288-L516)).
Do not call out from inside an event callback: the GUI defers its work with a timer, because the
callback runs on the IPC read stack
([UI backend.cpp L210-211](https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/src/zcash_wallet_ui_backend.cpp#L210-L211)).

**Timeouts.** The lp default deadline is 20 s. Backend send and job calls return at once. In the
core, `new_address` and `migration_status` wait up to 15 s on the wallet thread, a proposal up to
60 s (plus up to 30 s for a scan), and signing up to 300 s. The preview TTL is 120 s. Calls to
`tor_module` take 1 s to 10 min.

**metadata.json.** Core module: `"dependencies": [{"name": "zcash_wallet_backend", "version":
"~0.2.0"}]`, which pulls in the core, the node module and `tor_module`. The backend does **not**
pull in `zcash_wallet_ui`. Without the GUI, the default roles name an absent module, so nobody can
open a wallet or approve until `roles.json` names someone. ui_qml:
`"uses": [{"intent": "zcash.wallet.unlock"}]`.

**Shared session.** There is one open wallet per core instance, shared with the GUI. The user
closing or switching wallets ends your session, and a custodian's `open_wallet` silently closes
the user's wallet.

## 7. Configuration & persistence

- **Networks:** mainnet and testnet (regtest with `regtest.json` in the core's, backend's and node
  module's instance directories). The backend's active network is saved in `settings.json`
  (`{"activeNetwork"}`) and defaults to mainnet.
- **Server presets** ([node README L13-27](https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L13-L27)):
  `two-operators` (the default) enables zec.rocks and Stardust's US host on mainnet, and
  testnet.zec.rocks and ZombieCash on testnet. The other regions, Cake Wallet's server and
  ZombieCash's onion service are listed but off. `single` uses zec.rocks only. With a second
  operator enabled, its servers cross-check the chain the wallet reads every 2 minutes. In
  `identifying` mode the work is also split: sync and tips stay with the first server's operator,
  while lookups go to the other and sends try the other first
  ([core README L43-60](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L43-L60)).
- **Use Tor for** is per network, and a fresh install starts at **`identifying`** with
  `torUseChosen:false`. **By default, compact-block downloads and tip polls reach the first
  operator directly from the user's IP.** The GUI makes the user confirm the choice before the
  first wallet on each network.
- **Tor routing, fail-closed.** The core sends every call through Tor unless the routes say
  otherwise. The exceptions are servers on the user's network (private, loopback, CGNAT,
  link-local, `.local`, `.lan`, `.home.arpa`, `.internal`), https servers the user set to skip
  Tor, and in `identifying` mode the `sync` and `tip` classes. An onion service always goes
  through Tor
  ([core README L21-31](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L21-L31)).
  A route that needs a proxy when none is set is refused, by the node module (`"no proxy is
  set"`), by the backend before it starts a job, and by the core
  ([node README L3-11](https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L3-L11),
  [backend model.rs L138-183](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/model.rs#L138-L183),
  [core engine.rs L67-114](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L67-L114)).
- **How Zcash uses `tor_module`.** It sends no SOCKS traffic to it. Each gRPC call becomes one
  HTTP/2 `request` over IPC with an `isolation` key, and the core polls `response` every 50 ms
  ([core glue.rs L224-291](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/glue.rs#L224-L291)).
  `tor_module` does the TLS, keeps each module's circuits apart, allows 64 requests in flight per
  module, and starts Tor only when an app first asks
  ([tor README L36-46, L71-74](https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/README.md#L36-L74)).
  Compact blocks come in 1,000-block chunks from the tip down, one circuit per chunk and 50 blocks
  per call. The tip is polled every 30 s
  ([core README L32-42](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L32-L42)).
  The node module polls `tor_module.status` every 2 s until Tor is ready and every 30 s after, and
  checks the watched network's servers every 60 s. `tor_ui` (`tor.manage`) manages Tor itself;
  see [platform.md](platform.md).
- **Chain source** ([node README L57-85](https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L57-L85)):
  `public` (the default) reads from the server list. `local` reads from `zebrad_module` over IPC.
  `own` reads from the user's lightwalletd, reached directly on the user's network, through Tor
  as an onion, and otherwise as its `tor` switch says. For `local` and `own`, `set_local_sends`
  picks where sends go: `servers` (the default) sends through the public servers, **always over
  Tor**, while `node` sends through the node or that server so that no public server is
  contacted. Zebra's peers then see this computer send it.
- **zebrad_module config** (`configure(network, {…})` merges; unknown keys and wrong types
  refused; settings in `zebrad.json`)
  ([README L73-102](https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md#L73-L102)):
  `cacheDir` (`<instance>/<network>`), `peersetInitialTargetSize` 25, `listenAddr` (P2P;
  **`[::]:8233` / `[::]:18233`, every interface**, Zebra's defaults), `exposeLightwalletd` and
  `exposeJsonRpc` (both `""`, off), and `logFilter`. A mainnet node keeps about 300 GB. The node
  has no Tor.
- **Ports opened to other programs.** By default there are none besides Zebra's P2P listener; the
  wallet reaches Zebra only through `grpc()` over IPC. `exposeLightwalletd` opens Zebra's
  lightwalletd gRPC on TCP with **no TLS and no authentication**. `exposeJsonRpc` opens JSON-RPC
  with cookie auth (`<cacheDir>/.cookie`). `zebrad_ui` warns before turning either on, but
  `zebrad_module.configure` accepts any `host:port` from any caller
  ([README L104-128](https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md#L104-L128),
  [zebrad_ui README L22-26](https://github.com/logos-co/logos-zebrad-ui/blob/3b4f4e948b17065bd6576726cb71a18061e906e2/README.md#L22-L26)).
  `rpc()` takes an allow-list of methods, including `sendrawtransaction`, and never `stop`.
  `grpc()` answers `UNIMPLEMENTED` for `GetMempoolStream`.
- **Files** (each under that module's instance persistence path in Basecamp's `module_data/`;
  exact subpath unverified): the core keeps `wallets/<network>/<name>/{wallet.json, seed.age,
  dbkey.age, wallet.db, cache.db}`, a `migration-paused` flag, `core.log` (restarted past
  10 MB), and optional `callers.json` and `regtest.json`. The backend keeps `roles.json`,
  `settings.json` and optional `regtest.json`. The node module keeps `zcash_servers.json` (no
  secrets). zebrad keeps `zebrad.json`, `zebrad.log`, `unload.log` and `<network>/` (the chain).
  The core package ships `sapling-spend.params` and `sapling-output.params` beside the plugin.

## 8. Gotchas and open questions

- **Signing happens at approval, with the password**, which is unlike Monero, where the build
  signs. But the password still crosses UI → backend → core as a plain argument. Never log call
  args; Basecamp captures module stdout/stderr.
- **Ungated reads expose the whole wallet** (balances, history, memos, sends under review) to
  any loaded module. Role gates do not cover reads.
- **`zebrad_module` is ungated** and can open an unauthenticated lightwalletd port on any
  address. `zcash_wallet_cli`, once enrolled, relays for any caller.
- Default Use Tor for is `identifying`: block downloads are not over Tor unless the user picks
  `all`. Headless custodians are not prompted.
- The default network is **mainnet**.
- Amounts are integer zatoshis as JSON numbers; `"100000"` as a string is refused.
- `new_address` needs a role, and history does not attribute receipts to addresses. Per-request
  addresses do not give per-request matching.
- `open_wallet` closes any open wallet without asking. One send slot at a time; a 120 s preview
  TTL.
- From reading (untested): a multi-address shielding (empty address) reports `failed` even when
  the first transaction was accepted and the rest are scheduled. The backend marks a send `sent`
  only if every transaction has `accepted:true`, and scheduled ones carry `accepted:null`
  ([glue.rs L363-371](https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L363-L371),
  [engine.rs L572-588](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L572-L588)).
- `logosctl watch zcash_wallet_cli` with no filter publishes every reply, including
  `reveal_seed`'s ([CLI README L13-17](https://github.com/logos-co/logos-zcash-wallet-cli/blob/c211533df4eefc812caf4d534399566f9bc6d12c/README.md#L13-L17)).
- The GUI's no-secret-in-a-PROP rule **is enforced** by CI here, unlike Monero's
  ([ci.yml L44-57](https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/.github/workflows/ci.yml#L44-L57)).
- `caller_identity` returns no `kind` despite its contract description. The `history` contract
  under-documents its row.
- Open: whether the GUI adopts third-party sends while its view is closed; mempool visibility of
  incoming shielded payments; the exact `module_data/` subpath; and whether `roles.json` and the
  wallet files get restrictive permissions on each platform.
