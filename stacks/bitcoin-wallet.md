# Bitcoin wallet stack

**Pinned at:** Basecamp 0.4.2 (`12e3506`, 2026-12-11), catalog index 2026-12-19T10:20Z; bitcoin_node_module 0.2.1 (`536d205`), bitcoin_wallet_backend 0.2.1 (`7de31b9`), bitcoin_wallet_cli 0.2.1 (`6c00ae1`), bitcoin_wallet_core_module 0.2.2 (`89b7861`), bitcoin_wallet_ui 0.2.1 (`58d51e9`), bitcoind_module 0.2.2 (`b791c5b`), bitcoind_ui 0.2.1 (`6d45080`).

Seven catalog packages, none bundled in Basecamp 0.4.2, all first published to the default catalog
on 2026-11-28 (no 0.1.x was ever published) and re-released signed on 2026-12-11. Since the
2026-12-15 index every dependency they resolve to is signed too, so Basecamp 0.4.2 can install all
seven from the catalog (§12). Every claim
below was read at the commits in `registry.json`, not at HEAD, and links go to the source at that
commit.
**unverified** or **inferred** marks anything not confirmed in code or not exercised.

The stack meets three other stacks at its edge. Signing, wallet opening and every module's data
keys go through `signer_manager_module` 0.2.2 (`8ed1bd9`, [key-custody.md](key-custody.md)). The
person creates and restores accounts in the keys app (`evm_keystore_ui`) and unlocks, allows opens
and approves sends in the Signer app (`evm_signer_ui` 0.2.2 `56c343b`, or `evm_signer_cli`
headless), both in [evm-wallet.md](evm-wallet.md). Network sources reach Tor through `tor_module`
0.2.1 (`9f12105`, [platform.md](platform.md)). This doc describes those only at the boundary.

| catalog name | repo @ pinned commit |
|---|---|
| `bitcoin_wallet_core_module` | [logos-bitcoin-wallet-core-module@89b7861](https://github.com/logos-co/logos-bitcoin-wallet-core-module/tree/89b7861430816ed7f69112b1487cbf6234107785) |
| `bitcoin_wallet_backend` | [logos-bitcoin-wallet-backend@7de31b9](https://github.com/logos-co/logos-bitcoin-wallet-backend/tree/7de31b9b056ea17c0feaaa08f9b20e92aff5f930) |
| `bitcoin_node_module` | [logos-bitcoin-node-module@536d205](https://github.com/logos-co/logos-bitcoin-node-module/tree/536d20583d465df6e5b67985a5ab98d395a7539c) |
| `bitcoind_module` | [logos-bitcoind-module@b791c5b](https://github.com/logos-co/logos-bitcoind-module/tree/b791c5b3c88d327528dc69135bb9b14428f9307a) |
| `bitcoind_ui` | [logos-bitcoind-ui@6d45080](https://github.com/logos-co/logos-bitcoind-ui/tree/6d45080af1f1597b35272512b4baa6cf1923756f) |
| `bitcoin_wallet_ui` | [logos-bitcoin-wallet-ui@58d51e9](https://github.com/logos-co/logos-bitcoin-wallet-ui/tree/58d51e910f4c1c4918e926b2bc469e9bbb83ada8) |
| `bitcoin_wallet_cli` | [logos-bitcoin-wallet-cli@6c00ae1](https://github.com/logos-co/logos-bitcoin-wallet-cli/tree/6c00ae174f09585b5b2994e6d405abc1cad83581) |
| (build input) | [logos-bitcoin-core-nix@bcd7a5f](https://github.com/logos-co/logos-bitcoin-core-nix/tree/bcd7a5f353193048bdf375b01d05bad570b2b7c5): Bitcoin Core 31.3 as `libbitcoind_c`, pinned by bitcoind_module's `flake.lock` |

## 1. Design in one paragraph

`bitcoin_wallet_core_module` (Rust) is a **watch-only** BDK wallet (`bdk_wallet` 3.2.1,
`bdk_electrum` 0.24.1, a patched `bdk_kyoto` 0.19.0 on a patched `bip157` 0.9.0, `bdk_bitcoind_rpc`
0.22.1). It **holds no keys**: a person opens a wallet for it in the Signer app, which hands it the
public descriptors, and approves each send there, where the account's signer signs a PSBT
([core README L3-L27][c-readme-open]). Its database is SQLCipher, keyed by a key of its own that
`signer_manager_module` derives for it once the person unlocks the wallet. A single **chain
authority** (your node, else the Kyoto light client, else the most-work chain among the Electrum
servers) feeds one validated header chain, and every server answer is checked against it before BDK
sees it ([L68-L104][c-readme-authority], [L403-L441][c-readme-checks]).
`bitcoin_wallet_backend` (Rust) is the coordinator every surface should use: one custodian role,
a sealed wallet registry, and every send from request to settlement. **Any named module may request
a send; a person approves it in the Signer app** ([backend README L1-L34][b-readme-roles]).
`bitcoin_node_module` (Rust) owns each network's sources, the Tor setting and Kyoto's peer books,
and answers a route table per role; it carries no wallet traffic ([node README L1-L10][n-readme-top]).
`bitcoind_module` (C++) runs Bitcoin Core 31.3 in-process and serves an allowlist of its RPC over
Logos IPC ([bitcoind README L1-L38][d-readme-api]). Surfaces: `bitcoin_wallet_ui` (the app, whose
backend, the core module `bitcoin_wallet_ui_backend`, is the default custodian), `bitcoind_ui` (the
node app) and `bitcoin_wallet_cli` (headless relay for `logosctl`).
Unlike the Monero stack, the review step governs **signing**, not only broadcast: nothing in this
stack can sign.

## 2. Modules

| module | type / interface | role | holds key material? | depends on (metadata.json) |
|---|---|---|---|---|
| `bitcoin_wallet_core_module` | core / cdylib (Rust) | BDK engine, chain authority, server checks, sends, jobs | **No private keys.** Descriptors and its database key in memory while open | `signer_manager_module ~0.2.0` |
| `bitcoin_wallet_backend` | core / cdylib (Rust) | custodian gate, sealed registry and send records, relays source settings | No; its own data keys for its sealed files | `bitcoin_wallet_core_module ~0.2.0`, `bitcoin_node_module ~0.2.0`; `interface_dependencies` `wallets` (bound to `signer_manager_module` at runtime) |
| `bitcoin_node_module` | core / cdylib (Rust) | per-network sources, Use Tor for, route table, Kyoto peer books, health probes | No; stores remote-RPC credentials owner-only | `tor_module ~0.2.0`; optional `bitcoind_module ~0.2.0` |
| `bitcoind_module` | core / universal (C++) | Bitcoin Core 31.3 in-process: config, start/stop, status, `rpc()` allowlist, log | No (`-disablewallet`) | none; optional `tor_module ~0.2.0` |
| `bitcoin_wallet_ui` | ui_qml, `"backend": "module"` | the wallet app; its backend `bitcoin_wallet_ui_backend` is the default custodian and asks, through `intents_module`, for `wallets.unlock`, `evm.signing.approve`, `evm.accounts.manage`, `tor.manage`, `bitcoin.node.configure` | No (no signing secret crosses its `.rep`) | `bitcoin_wallet_backend ~0.2.1`, `signer_manager_module ~0.2.0`; `interface_dependencies` `intents` |
| `bitcoind_ui` | ui_qml, `"backend": "module"` | node manager; provides `bitcoin.node.configure` (handoff), answered only by its backend `bitcoind_ui_backend` through `intents_module` | No | `bitcoind_module ~0.2.0`; `interface_dependencies` `intents` |
| `bitcoin_wallet_cli` | core / cdylib (Rust) | headless relay of backend methods for `logosctl`; `prompt` events for sends awaiting approval | No; never handles a password | `bitcoin_wallet_backend ~0.2.0` |

Every range resolves against the catalog to a signed release (`signer_manager_module` and
`bitcoind_module` 0.2.2, the rest, `tor_module` included, 0.2.1), so Basecamp 0.4.2 installs them
(§12). The
derived `.lidl` of the Rust modules prints `depends []` although `metadata.json` declares
dependencies. Two calls are **not declared**: the core calls
`bitcoin_node_module` (`route_table`, `report_peers`, `source_credentials`) and `bitcoind_module`
(`rpc`) by name ([core glue.rs L420-L486][c-glue-ipc]), and the backend reaches the signer manager
only through `interface_dependencies` ([glue.rs L243-L246][b-glue-manager]). See §8 for what that
means under `--access-policy enforce`.

## 3. Dependencies and call direction

```mermaid
flowchart LR
  WUI["bitcoin_wallet_ui (ui_qml)<br/>its backend bitcoin_wallet_ui_backend<br/>is the default custodian"] -->|"lp calls (from the backend)"| BE["bitcoin_wallet_backend<br/>custodian gate, registry, sends"]
  CLI["bitcoin_wallet_cli"] -->|"as itself (custodian once enrolled)"| BE
  X["another module"] -->|"request_send, reads"| BE
  X -.->|"ungated: build_send, close_wallet, reads"| CORE
  BE --> CORE["bitcoin_wallet_core_module<br/>BDK watch-only, chain authority<br/>SQLCipher DB"]
  BE -->|"source settings, set_wallet_open"| NODE["bitcoin_node_module<br/>sources, routes, peer books"]
  CORE -->|"route_table, report_peers, source_credentials"| NODE
  CORE -->|"request_open, request_approval, data_key"| SM["signer_manager_module<br/>(key-custody)"]
  BE -->|data_key| SM
  WUI -->|"roster, wallets"| SM
  SM --> SIG["keystore_module / Keycard signers"]
  SUI["evm_signer_ui (Signer app)<br/>its backend evm_signer_ui_backend<br/>is the approver"] -->|"approve, approve_access"| SM
  WUI -.->|"intents via intents_module: wallets.unlock, evm.signing.approve"| SUI
  WUI -.->|"intent via intents_module: evm.accounts.manage"| KUI["evm_keystore_ui (keys app)"]
  WUI -.->|"intent via intents_module: bitcoin.node.configure"| DUI["bitcoind_ui (ui_qml)"]
  DUI --> BD["bitcoind_module<br/>Bitcoin Core 31.3 in-process"]
  CORE -->|"rpc() over IPC (your node in Logos)"| BD
  NODE -->|"local_node: status()"| BD
  NODE -->|"status(): SOCKS port"| TOR["tor_module (platform)"]
  BD -.->|"SOCKS port for private broadcast"| TOR
  CORE ==>|"Kyoto P2P, Electrum, remote RPC; Tor per route"| NET[("Bitcoin network and servers")]
  BD ==>|"P2P sync direct; own sends over Tor"| NET
```

The core makes every network connection of the wallet itself, with the proxy and routes the node
module's `route_table` gives it. The node module only probes servers (address-free calls) and
harvests peers.

## 4. Who holds keys

| secret | where it lives | who can get it |
|---|---|---|
| Seed phrase, private keys | the signers behind `signer_manager_module`: `keystore_module` files, Keycard devices | no module in this stack |
| Signing password, device PIN | typed in the Signer app | no module in this stack ([UI README L297-L303][u-readme-secrets]) |
| Account descriptors and xpub | the core's memory while the wallet is open; on disk only inside the encrypted database (a `strings` scan of the files finds none, [core README L977-L992][c-readme-spike4]) | the backend through the core's `descriptors()`; custodians through the backend's `descriptors()` (a call result, never an event). They reveal the wallet's whole history |
| Wallet database key | the core's memory; derived by the signer manager as `HKDF(seed key, module ‖ scope ‖ generation)` with scope `wallet/<roster key>` | only the core: `data_key` answers the caller's own keys ([core README L28-L35][c-readme-storage], [signer manager specs L227-L265][sm-specs-wallets]) |
| Backend's sealed files (`wallets.sealed.json`, `sends.sealed.json`) | keys from `data_key` scopes `wallets` and `sends` | only the backend ([backend README L138-L164][b-readme-data]) |
| Remote node RPC username and password | `bitcoin_sources.json`, owner-only | only the core (`source_credentials`); `get_sources` says `hasCredentials` ([node README L46-L48][n-readme-sources]) |
| Core RPC cookie | `.cookie` in the network's data directory, owner-only, only while `exposeRpc` is on | any program running as the user ([bitcoind README L270-L285][d-readme-expose]) |

The core never takes a password, phrase or key; a unit test fails on a contract parameter named
like one ([core README L545-L548][c-readme-callers]). Closing a wallet calls `close_account` and
forgets the key. Unload cannot reach the manager, so it skips `close_account`; the open grant ends
when the manager restarts or the wallet is opened again ([L1027-L1028][c-readme-notyet]).

## 5. What is gated, and by what

**Capabilities: none.** Every core module in this stack declares `"capabilities": []`, the two
apps declare none, and none checks `capability_module`. **Inter-module access policy:** Basecamp
0.4.2's `--access-policy` is still **off by default**, so any loaded module may call any other
([Basecamp README L439-L482][bc-policy]). An app's backend running as a core module is the
exception: only its own view and `intents_module` may call it. The gates below are the modules'
own checks of the host-pushed caller (`logos_rust_sdk::current_caller()`). Gated methods refuse the
host anchor (`logosctl`) unless a test-only `callers.json` sets `allowHost`; ungated methods and
`bitcoind_module` answer it.

**Human approval** is the real boundary. Two things need a person in the Signer app:
- **Opening a wallet.** The core's `request_open` waits for the person to unlock the wallet (if
  locked) and allow the open; only then does the core get descriptors and its database key.
- **Every signature.** `sign_and_broadcast` sends `request_approval` with one `psbt` leg; the
  manager reads the PSBT itself, the person approves with a password or on a device, and the manager
  verifies every signature before the core can collect it ([signer manager specs L17-L50][sm-specs-flow]).

**Core gate** ([gate.rs L1-L49][c-gate], [engine.rs L57-L59][c-backend-only], [glue.rs L113-L235][c-glue-gate]):

| gate | methods |
|---|---|
| backend only (`bitcoin_wallet_backend`) | jobs `sign_and_broadcast`, `cancel_send`, `abandon_send`, `set_birthday`, `set_gap_limit`; `addresses`, `set_address_label`, `descriptors`, `clear_suspect`, `reload_routes` |
| **anyone** | jobs `open_wallet`, `close_wallet`, `build_send`, `bump_fee`, `rebroadcast`; `status`, `balance`, `next_address`, `current_address`, `utxos`, `history`, `fee_rates`, `address_valid`, `sources_status`, `exposure`, `preview`, `list_wallets`, job reads (with the receipt) |

**Backend gate** ([gate.rs L162-L228][b-gate]). Refusals are exactly `{"ok":false,"error":"not authorized"}`.

| gate | methods | default holders |
|---|---|---|
| custodian | `configure`, `set_active_network`, `open_wallet`, `close_wallet`, `descriptors`, `set_birthday`, `set_gap_limit`, `receive_addresses`, `set_address_label`, `set_sources`, `set_source`, `set_proxy`, `set_tor_use`, `set_local_sends`, `set_own_peers`, `peer_list`, `clear_suspect`, `rebroadcast`, `abandon_send` | `["bitcoin_wallet_ui_backend"]` |
| any named module | `request_send`, `request_fee_bump` | — |
| the requester or a custodian | `cancel_send` (an unknown id is refused like a foreign one, so ids can't be probed) | — |
| ungated | `caller_identity`, `list_networks`, `list_wallets`, `job_status`, `wallet_status`, `balances`, `history`, `receive_address`, `current_address`, `fee_rates`, `address_valid`, `format_btc`, `parse_btc`, `sources`, `source_health`, `probe`, `exposure`, `send_status`, `list_sends` | — |

`configure` is **custodian-only** here (in the Monero backend it is ungated), total (`{}` leaves
nobody), refuses unknown keys and is saved to `roles.json`; an unreadable `roles.json` means
nobody. There is no approver role ([backend README L12-L34][b-readme-roles]).

**Since 0.2.1 the default custodian is the app's backend, not its view.** The wallet app runs its
backend as the core module `bitcoin_wallet_ui_backend`, which calls as itself; `bitcoin_wallet_ui`
is now refused like any other caller. A `roles.json` saved by 0.2.0 names `bitcoin_wallet_ui`; 0.2.1
reads that entry as `bitcoin_wallet_ui_backend` and logs the file's path until the file is edited
or `configure` rewrites it ([gate.rs L6-L12, L119-L143][b-gate-roles], [backend README
L36-L45][b-readme-upgrade]). Backend 0.2.0 refuses the 0.2.1 app's custodian calls (its reads still
work), which is why the app needs `~0.2.1` ([UI README L318-L331][u-readme-backend]). On Basecamp
0.4.2 a package under an app's `<name>_backend` name installs only if a Logos key signed it
([#643](https://github.com/logos-co/logos-basecamp/pull/643)), so an unsigned package can no
longer take the custodian's name (read from the release notes, not run).

**Node module gate** ([gate.rs L1-L62][n-gate], [glue.rs L141-L217][n-glue-gate]): reads are open
(`get_sources`, `source_health`, `probe`, `peer_list`, `local_node`, `config_status`); every change
is backend only and refused while a wallet is open on that network; `route_table` and
`report_mismatch` take the backend or the core; `report_peers` and `source_credentials` the core only.

**bitcoind_module: no gate.** `configure`, `start`, `stop`, `flush`, `resetData` and `rpc` answer
every module and the host ([impl.h L70-L74][d-impl-rpc]). `rpc` is limited to an allowlist:
`getblockchaininfo`, `getblockcount`, `getblockhash`, `getblockheader`, `getblock`,
`getblockfilter`, `getblockfrompeer`, `getrawmempool`, `getmempoolentry`, `getrawtransaction`,
`sendrawtransaction`, `estimatesmartfee`, `getnetworkinfo`, `getpeerinfo`, plus mining on regtest
([rpc_allowlist.h][d-allowlist]).

**bitcoin_wallet_cli: no caller check.** It relays to the backend as itself, so once enrolled as a
custodian it performs custodian calls for whoever calls it, as the Monero CLI does
([glue.rs L280-L300][l-glue-open]).

**Who the person sees.** The core is the signer manager's requester for every Bitcoin open and send,
with fixed purposes ("Bitcoin send", "Raise the fee of a Bitcoin send") and a fixed open reason
([manager.rs L57-L65, L130-L134][c-manager]). The Signer app shows the manager's own reading of the
PSBT (recipients, change, fee), but **not which module asked the backend for the send**; the backend
keeps that as `requester` in `send_status`. From reading, not exercised: if a person ever grants a
signing unlock "without asking" that covers `bitcoin_wallet_core_module`, every module that can call
`request_send` gets its sends signed unseen ([signer manager specs L348-L362][sm-specs-terms]).

**What a co-loaded module can do today** (default policy):
- Through the backend: request sends and fee bumps (each needs the person); hold the wallet's one
  open send until it settles (an offer nobody claims expires after 60 s, but once the Signer app
  shows it there is no timeout); read balances, history and every module's sends (`list_sends`
  shows each `requester`, `approvalHandle` and `txid`); reveal new receive addresses.
- Through the core directly: `close_wallet` the person's wallet; start `open_wallet`, which puts an
  open request in front of the person under the core's name; `build_send` with `sendMax`, which locks
  every confirmed coin (`lock_outpoint`, persisted) where only the backend can `cancel_send` it. A
  reopen releases locks of previews that never reached `broadcasting`, so the coins stay frozen until
  then ([engine.rs L926-L939, L1186-L1214][c-engine-build], [core README L490-L492][c-readme-sends];
  **inferred** from code, not exercised). Read `utxos`, `history`, `balance`, `exposure`.
- Through `bitcoind_module`: stop or start the node, `resetData`, and `configure` `exposeRpc`,
  `privateSends: false`, `proxy`, `addNodes` or `dataDir` for the next start; broadcast any
  transaction with `rpc("sendrawtransaction")`.
- Through the signer manager: its `configure` is ungated for now, so a module can name itself
  approver ([signer manager specs L92-L94][sm-specs-configure]); see [key-custody.md](key-custody.md)
  for what that does and does not let it do.
- It **cannot** sign or move coins without a person approving, read the database key or any private
  key, change sources through the node module, or read RPC credentials.

## 6. Flows (backend API unless noted)

All backend methods return a **JSON string** `{ "ok": true, … }` or `{ "ok": false, "error", "code"? }`.
Amounts are decimal strings of satoshis, each with a `…Btc` twin; `format_btc` and `parse_btc` are
exact and refuse more than 8 decimals. Long operations answer a backend `jobId` (`job_status`); the
core's receipts never leave the backend. A busy core answers empty amounts, **never zero**
([backend README L203-L233][b-readme-else]). Full signatures: [backend glue.rs L27-L153][b-glue-trait].

**Networks.** `mainnet`, `testnet4`, `signet`, and `regtest` when the backend, core and node module
each hold a `regtest.json`. The backend's active network **defaults to `mainnet`**
([glue.rs L478-L481][b-glue-default]) and persists in `settings.json`. `set_active_network` is
custodian-only, refused with `wallet_open`, `send_open` or `busy`, and queued while a close settles
([backend README L166-L172][b-readme-switch]).

**Create / restore.** Not in this stack. Accounts are created and restored in the keys app
(`evm_keystore_ui`, which the wallet app asks for with `evm.accounts.manage`); device accounts come
from the Keycard signers. Families: `bitcoin` (native segwit, `wpkh`) and `bitcoin_taproot` (`tr`).
What a restore needs here is a **birthday**: `open_wallet`'s `birthday` (a height, or `YYYY-MM-DD`
mapped to a height 288 blocks below), else one kept from an earlier open, else the family's
activation height (segwit 481,824, taproot 709,632 on mainnet) with `needsBirthday: true`; the core
is the only place it is kept ([core README L40-L52][c-readme-birthday]). `set_birthday({ date } |
{ height })` (custodian, a job) sets one later and rescans. `gapLimit` (20 to 1000, default 20)
sets how far past the last used address scans look; `set_gap_limit` changes it.

**Open** ([backend README L47-L87][b-readme-open], [core README L11-L27][c-readme-open]):
1. `open_wallet({ group? | family?, network?, birthday?, gapLimit?, label? })` (custodian) →
   `{ ok, jobId }`. Refused while a wallet is open. The backend tells the node module the wallet is
   open (`set_wallet_open`), which locks that network's source settings until it closes.
2. The core calls `request_open`; `wallet_status` shows `state: "awaiting_open"` and
   `openHandle: "sma_…"`. The app's backend asks for `wallets.unlock` with `{ openHandle }` through
   `intents_module` ([app backend L1280-L1283][u-be-unlock]); the Signer app unlocks the wallet if
   needed, then asks the person to allow the open.
3. On consent the core fetches `{ group, family, chain, network, external, internal, fingerprint, seed }`,
   asks `data_key` for its database key, opens or creates the database, and runs a full scan.
   `job_status` → `{ group, family, network, created, reset, fingerprint, birthday, needsBirthday, gapLimit }`.
   A wallet whose seed is still locked answers `locked`. `reset: true` means the old database could
   not be opened with any key of the seed and was set aside.
4. `close_wallet()` (custodian) withdraws open sends first and is refused while one is going out.

`list_wallets()` → `{ ok, active, wallets: [{ group, seed, family, network, label, birthday, gapLimit, … }], locked }`:
wallets opened before whose seed is unlocked; `locked` counts the rest.

**Sync and status.** `wallet_status()` passes the core's status through: `state:
no_wallet|awaiting_open|opening|syncing|ready|closing|failed`, `network`, `seed`, `synced`,
`authority: { kind: local_node|kyoto|electrum_headers, height, tipAgeSecs, peers, asked, headers, catchingUp }`,
`kyoto`, `node`, `needsBirthday`, `rescanFrom`, `lastReorg`, `openHandle`, plus `syncPercent`,
`activeNetwork`, `label` and `openSend`. `synced` is false with no authority progress or a tip
older than an hour ([core README L494-L503][c-readme-api]).

**Receive.** `receive_address()` → `{ address, index, fresh, unused, gapLimit }`: a fresh address,
or, once `unused` unused addresses reach the gap limit, the first unused one with `fresh: false`.
`current_address()` is the first unused one, revealed only when none is. `receive_addresses` and
`set_address_label` are custodian-only (labels are the person's notes). Incoming payments show in
`history(page)` rows with `intent: "receive"` and `state:
confirmed|waiting|unchecked|pending|sent|replaced`. **Kyoto has no mempool view**: an unconfirmed
incoming payment shows as `pending` only from a history server (an Electrum server with History on)
or your node ([core README L296-L304][c-readme-kyoto-bcast]).

**Send** ([backend README L89-L136][b-readme-sends], [core README L460-L492][c-readme-sends],
[sign_and_broadcast engine.rs L963-L1073][c-engine-sign]):
1. `request_send({ recipients: [{ address, amountSat | amountBtc }], feeRate? | target?, sendMax?, smallChangeToFee? })`
   (any named module; 1 to 100 recipients; an address may be a BIP21 URI; `target` is `fast`,
   `normal`, `slow` or a block count) → `{ ok, requestId: "sN" }`. **One open send per wallet.**
2. `preparing`: the core builds an unsigned PSBT from confirmed coins only and locks its inputs.
   Amounts below the address's dust limit fail with code `dust` (`address_valid`'s `dustSat`).
3. `awaiting_approval`: `send_status` carries `approvalHandle: "smh_…"` and a `summary` (recipients,
   change, fee, total, warnings). The app's backend asks for `evm.signing.approve` with `{ handle }`
   through `intents_module` ([app backend L1290-L1293][u-be-approve]). Basecamp puts such an ask in
   front of the person at once only just after a click in the app, so one that follows the slow
   open or build may wait unseen until Ask again; the Signer app also shows the open and the send
   itself ([UI README L355-L366][u-readme-intents]).
4. `committing`: the core collects the signed PSBT, checks the unsigned transaction is the one it
   built, verifies every signature over sighashes it computes itself, finalizes, stores the record as
   `broadcasting`, then broadcasts through the `broadcast` role.
5. Final: `sent` (with `txid`, `broadcast: seen|requested|unknown`, `via`), `failed`, `cancelled`
   or `unknown`. Failures carry `errorCode`: `rejected`, `expired`, `cancelled`,
   `insufficient_funds`, `dust`, `no_route`, `not_sent`, `busy`, `refused`, `no_wallet`,
   `signer_unavailable`, `invalid`, `failed`, or the backend's `coins_changed`, `core_lost`,
   `backend_restarted`.

An offer nobody claims within 60 s fails `expired` and unlocks the inputs. `unknown` means it may
have left: `rebroadcast` (custodian), `request_fee_bump({ txid, feeRate })` (RBF, approved like any
send) or `abandon_send({ txid })` (custodian), never a new send from other coins. Send records survive
restarts and are reconciled with the core's own records.

## 7. Network sources and privacy

**Source kinds** ([node README L12-L56][n-readme-sources]):

| kind | what it fills | learns the wallet's addresses? |
|---|---|---|
| `kyoto` (BIP157/158 light client, peers from the node module's books) | chain, history through block filters, broadcast; only the relay floor for fees | no |
| `electrum` (`ssl://`, or `tcp://` for onion services and your own network) | fees and tip checks; history and pending only when `history` is on; the chain only when Kyoto and your node are off | only with `history` on, recorded in `exposure()` |
| `local` (`bitcoind_module`) or `rpc` (Bitcoin Core at an address) | your node, **asked alone**: chain, history (scanned locally with its block filters), pending, fees, broadcast | no; it receives no addresses (an `rpc` node sees which blocks the wallet reads: **inferred**) |

**Defaults** (`init_defaults`, [node README L58-L88][n-readme-defaults]): per network, Kyoto on and
one Electrum server for fee rates only (history off): mainnet Blockstream's Electrum onion, testnet4
an onion Fulcrum; signet runs Kyoto alone with the relay floor as its fee. Every other source is off.
Peer lists are compiled in, unsigned and marked provisional ([L208-L226][n-readme-peers]).

**Use Tor for**, per network (`set_tor_use`, custodian; [node README L122-L152][n-readme-toruse],
[core README L204-L233][c-readme-kyoto-tor]):
- `all`: every connection through Tor.
- `identifying`, **the default for a new install** (`torUseChosen: false`,
  [store.rs L105-L107][n-store-default]): servers as in `all`; Kyoto takes headers, filter headers
  and filters **directly from clearnet peers**, and fetches each matched block and sends each
  transaction over Tor as one-shot errands to random onion peers on fresh circuits. Clearnet peers
  see this IP running a light client; onion peers see one block request per circuit.
- `none`: everything direct; `tor_module` is never asked.

The app asks once per network before the first account there; the backend does not enforce that, and
the 0.2.1 CLI cannot call `set_tor_use`. Your own node at an address keeps its own Tor switch in every
mode; a server on your own network is always reached directly.

**Claim: "fail-closed: a source routed through Tor never falls back to a direct connection."**
Confirmed. The node module leaves such a source unrouted without a Tor route
([node README L42-L43][n-readme-sources], [node.rs L320-L333][n-unrouted]), and the core marks any
`tor` or `onion` route down with "routed through Tor, and no proxy is set"; in `identifying` with no
proxy the Kyoto split is down rather than half running ([routes.rs L261-L300][c-routes-down]). The
claim covers routes, not modes: `none` and `identifying`'s chain sync are direct by design.

**Claim: "a chain authority every server answer is checked against."** Confirmed, with its limits.
Every header from any source passes linkage, proof of work, the network's difficulty rules (mainnet
retargets, testnet4's BIP94), median time past and a two-hour future bound; the most-work valid chain
wins. Server answers are re-hashed against the txids asked for, and each anchor needs a merkle proof
against the authority's header (depth checked against a coinbase proof); anchors above the tip wait,
mismatches drop with the source marked suspect, and anchors below the chain's start are shown
`unchecked` ([core README L68-L104, L403-L458][c-readme-checks]). This is header-chain (light client)
security, not full validation, unless your node is the authority. Signet headers are checked only
against their own target. With Kyoto and your node off, the authority is the most-work chain among
the enabled Electrum servers.

**Claim: bitcoind "sends its own transactions over Tor (private broadcast) while it syncs directly."**
Confirmed for the default: `privateSends` defaults to true except on regtest, and a start passes
`-onion=<tor_module's SOCKS port> -privatebroadcast` without `-proxy`, so the node syncs over
clearnet and each of its own transactions goes to 3 fresh onion or Tor-proxied peers on separate
circuits and stays out of its mempool until heard back ([bitcoind README L79-L104, L106-L198][d-readme-private]).
Not fail-closed at start: without `tor_module` or its SOCKS port the node starts `unavailable` and
broadcasts the ordinary way; once running `on`, a closed port turns it to `waiting` and nothing goes
out directly. Transactions still waiting for private broadcast are lost on a manual stop, an unload
or a crash ([L262-L264][d-readme-lost]). With `proxy` set, every connection goes to onion services
through it.

**Sending with your own node** (`set_local_sends`, custodian; [node README L154-L171][n-readme-sends]):
`servers` (the enabled Electrum servers, else the shipped onion server, always over Tor) or `node`.
Until the person picks, it follows the node in Logos's live `privateSends` (polled every 15 s):
`on` or `proxy` → the node, otherwise public servers. Your node at an address always defaults to
servers. Through your node a send is `seen` only once its mempool has it, else `requested`.

## 8. Contracts

Canonical contracts: `modules/<name>/<name>.lidl` (`bitcoin_wallet_core_module` 23 methods, 4
events; `bitcoin_wallet_backend` 41, 7; `bitcoin_node_module` 20, 3; `bitcoin_wallet_cli` 38, 3;
`bitcoind_module` 10, 1). The two ui_qml modules have only a `.rep` (`modules/<name>/interface.rep`).
Most methods take and return JSON in a `tstr`; the shape is in each method's `description` and in
the READMEs linked here.

Consumers build against committed copies (`dependency_overrides`): the backend's copies of the core
and node contracts match the released ones; the UI's copy of the backend lacks only the
`wallets_changed` event; the CLI's copy (2026-11-05) lacks `current_address`, `receive_addresses`,
`set_address_label`, `set_tor_use`, `set_local_sends` and `wallets_changed`, so the CLI cannot
relay them. Additions only, so the generated clients still load.

Under `--access-policy enforce` the undeclared calls in §2 (core → node module and `bitcoind_module`,
backend → signer manager) would be refused by the rule "a module may only call the modules it
declares as dependencies" (**inferred**, not exercised): the core would get no routes and fail closed,
and the backend would never open its sealed files. Basecamp's own limitations under `enforce` apply
too: views are not in the derived allow-list, and for an app whose backend is a core module (both
apps here) the derived rule for `<app>_backend` drops the view until it connects
([Basecamp README L473-L482][bc-policy]).

## 9. Platforms

All seven ship `darwin-arm64`, `linux-amd64`, `linux-arm64` and `windows-x86_64`, the full set the
catalog builds. The `.lgx` packages are 15 to 74 MB (the core is the largest). Windows is
cross-built and was exercised under `logosctl` (core README "Windows", bitcoind README "Verified").
A mainnet node in Logos keeps about 30 GB pruned, but its first sync downloads about 774 GB
([bitcoind_ui README L42-L44][du-readme-disk]); prune defaults are 2048 MiB on mainnet, 550 MiB
elsewhere. The core holds its header chain in memory, about 68 MB from mainnet's segwit checkpoint
([core README L1025-L1026][c-readme-notyet]).

## 10. Using this stack from another module

**Call target.** Call `bitcoin_wallet_backend`. Its backend-only core paths refuse you, and a send
started on the core directly can never be signed (`sign_and_broadcast` is backend-only).
`lp_invoke(client, "<method>", argsJson, …)` takes a JSON **array** of positional args; most
methods take and return `tstr`, so a JSON document arrives double-encoded. Check
`caller_identity()` once: it must say `kind: "module"`, or `request_send` is refused.

**metadata.json.** `"dependencies": [{"name": "bitcoin_wallet_backend", "version": "~0.2.0"}]`
pulls the core, the node module, `signer_manager_module`, `keystore_module` and `tor_module`. It
does **not** pull `bitcoin_wallet_ui` (whose backend is the default custodian), the Signer app or
the keys app: without the Signer app nobody can allow an open or approve a send. Since the
2026-12-15 index Basecamp 0.4.2 installs this dependency from the catalog (§12). See
[guides/calling-official-modules.md](../guides/calling-official-modules.md) and
[guides/compatibility.md](../guides/compatibility.md).

**Opening.** A non-custodian cannot open a wallet, and `bitcoin_wallet_ui` provides no intent
("open", "pay" or "review"). Ask the person to open it in the Bitcoin Wallet app, then check
`wallet_status()` (`state` `ready` or `syncing`, the `network` you expect). Becoming a custodian
(`configure` from an existing custodian, or `roles.json` plus a reload) also grants source
settings, descriptors and `abandon_send`, far more than a payments feature needs. One wallet is
open per core instance, shared with the app: the person closing or switching ends your session.

**Receiving.** `receive_address()` per payment request; match incoming `history` rows
(`intent: "receive"`) by address and use `confirmations` and `state` for settlement. Use
`balance_changed` and `wallet_state_changed` as triggers and keep a polling backstop. Each call
reveals a new address until `unused` reaches the gap limit (20 by default); after that you get the
first unused address again (`fresh: false`), so a module minting one address per invoice hits the
limit after 20 unpaid invoices. Under Kyoto alone you see a payment only once it confirms.

**Sending.** `request_send(…)`, then follow `send_status` or `send_status_changed`. At
`awaiting_approval`, ask for `evm.signing.approve` with `{ handle: approvalHandle }` through
`intents_module` (`request`, then `result` or the `settled` event) from your app's backend, and
declare `"uses": [{"intent": "evm.signing.approve"}]`, as the Bitcoin wallet app 0.2.1 does. The
Signer app 0.2.2 answers only from its backend through `intents_module`: its view no longer answers
Basecamp's QML intent path, so a view's `logos.request` gets no answer from it (read from the
source, not run). Or rely on the Signer app, which claims the head of its queue itself while its
backend is loaded ([evm_signer_ui backend L284, L502-L522][su-autoack]).
Expect `send sN is still open: one send at a time per wallet` ([sends.rs L405-L417][b-sends-one])
when the person is mid-send. You may `cancel_send` only your own requests
([glue.rs L1534-L1600][b-glue-send]). Treat `unknown` as possibly broadcast; never resend from other
coins.

**Swaps, PSBTs and adaptor signatures.** What an atomic-swap module (such as RFP-003's
[gateway-fm/lez-atomic-swaps](https://github.com/gateway-fm/lez-atomic-swaps), which uses Taproot
and MuSig2 adaptor signatures and drives its own Bitcoin Core, per [gaps.md](../gaps.md)) can get:
- **Fund a lock output: yes.** `request_send` pays any valid address on the network, P2TR and
  P2WSH included, with the person's approval, and returns the `txid`. It takes only
  `{ address, amount }` recipients: no raw scripts or `OP_RETURN`, no locktime or sequence, no
  unconfirmed inputs, and no PSBT in or out (the preview carries none, [send.rs L168-L215][c-preview]).
  The backend serves no raw transaction, so finding the lock output's `vout` needs another source,
  such as `bitcoind_module.rpc("getrawtransaction", …)` when the node in Logos runs (**inferred**).
- **Have the wallet's keys sign a PSBT you built: only plain spends.** Any named module may call
  `signer_manager_module.request_approval` with `{ group, xpub?, purpose, legs: [{ kind: "psbt", network, psbt }] }`,
  exactly one PSBT leg ([specs L194-L225][sm-specs-psbt]). The manager refuses before showing it:
  inputs this account can't sign, script paths, redeem or witness scripts, already-signed inputs,
  sighashes other than ALL (DEFAULT for taproot), and native segwit inputs without their previous
  transaction ([psbt.rs L232-L287][sm-psbt]). It returns the PSBT with signatures it has verified.
  A device that keeps its xpub sealed needs the xpub brought, which only a module the wallet is open
  for (or a custodian, via `descriptors`) has. Such a transaction bypasses the core: its inputs are
  not locked against the wallet's own sends (**inferred**).
- **Adaptor signatures, MuSig2 partial signatures, HTLC claim or refund: no.** The signer interface
  signs BIP143/BIP341 sighashes for the account's own keys, and the manager checks each result as a
  plain ECDSA or BIP340 signature. A swap module must hold its own swap keys for those legs.
- **Broadcast a transaction you built: not through this stack's wallet modules.** The core's
  `rebroadcast` takes only a txid already in the wallet; the node module's routes are readable only
  by the backend and the core. `bitcoind_module.rpc("sendrawtransaction", …)` is open to any module
  and uses private broadcast when it is on.
- **Receive a swap's payout: yes**, to a `receive_address()`.

## 11. History

The seven repos were created on 2026-10-13 (their git histories start on 2026-10-10), moved to
version 0.2.0 with `~0.2.0` dependency ranges on 2026-11-05, and were published to the default
catalog on 2026-11-28: about seven weeks from new repository to catalog. The Zcash stack, created
2026-10-08, reached the catalog the same day. Until then [gaps.md](../gaps.md) listed Bitcoin as
"not in the release", with 11 unreleased repos. The four not in the catalog are
`logos-bitcoin-core-nix` (the build input above), `logos-bitcoin-peer-list` (the crawler that writes
the compiled-in peer lists), `logos-bitcoin-privacy-tests` and `logos-bitcoin-windows-tests`.

On 2026-12-11 all seven were re-released, signed with Logos's new key: 0.2.1, and 0.2.2 for
`bitcoind_module`. The node module, the CLI and `bitcoind_module` change only their version number,
so that the release could be signed; the core also refreshes two crates in its lock for RustSec
advisories. The backend admits the app's backend instead of its view (§5). Both apps run their
backend as a core module, ask for or answer intents only through `intents_module`, and fit a
phone's width; they build with logos-module-builder 0.4.0 (`c1572d8`), the other five with
`76f0a7e`.

On 2026-12-18 the core alone moved to 0.2.2, signed, on the same builder: a lock-only refresh of the
`bitcoin` crate from 0.32.102 to 0.32.103
([#44](https://github.com/logos-co/logos-bitcoin-wallet-core-module/pull/44)), no code change. The
backend takes the core at `~0.2.0`, so it loads 0.2.2.

On 2026-12-14 the modules at the stack's edge followed, signed (index 2026-12-15):
`signer_manager_module` 0.2.2, whose default approver and custodian are now the Signer and keys
apps' backends, and `tor_module` and `tor_ui` 0.2.1, which admit and run the Tor app's backend
`tor_ui_backend`. None of the seven changed.

## 12. Known gaps and gotchas

- **Basecamp 0.4.2 installs the whole stack from the catalog since the 2026-12-15 index.** 0.4.2
  installs a package under a Logos name only if Logos signed it, dependencies included
  ([#643](https://github.com/logos-co/logos-basecamp/pull/643),
  [installer-common#23](https://github.com/logos-co/basecamp-installer-common/pull/23)). On the
  2026-12-11 index only `bitcoind_module` and `bitcoind_ui` passed: `tor_module` 0.2.0 and
  `signer_manager_module` 0.2.1 were unsigned, and the Signer app 0.2.2 and the keys app 0.2.1
  needed a `signer_manager_module ~0.2.2` the catalog didn't have. `tor_module` 0.2.1 and
  `signer_manager_module` 0.2.2 are now published and signed, so every range here, and the Signer
  and keys apps' and `tor_ui` 0.2.1's, resolves to a signed release. `bitcoind_module` lists
  `tor_module` only as optional; installed without it, it starts with private broadcast
  `unavailable`, so `rpc("sendrawtransaction")` goes out the ordinary way (**inferred**). Read from
  the index and source, not run. Neither app calls `Qt.openUrlExternally` or loads native code
  through a qmldir, so 0.4.2's other app limits change nothing here.
- **Upgrade the apps together.** The wallet app 0.2.1 needs backend 0.2.1, and its asks go only
  through `intents_module`, so only providers that answer there answer it: the Signer app 0.2.2
  and `tor_ui` 0.2.1 (the catalog's only Tor app), each from its backend. The Signer app 0.2.1 and
  `tor_ui` 0.2.0 answer only on Basecamp's QML intent path and don't answer it
  ([UI README L355-L366][u-readme-intents], [tor_ui README L54-L57][tu-readme-intents]). Those
  backends need the matching modules: `signer_manager_module` 0.2.2 is the first whose default
  approver is `evm_signer_ui_backend` ([gate.rs L4-L11][sm-gate-defaults]), and `tor_module` 0.2.1
  the first to admit `tor_ui_backend` to its management calls ([gate.rs L6-L8][tm-gate-app]);
  `tor_ui` 0.2.1 depends on `tor_module ~0.2.1`. `bitcoind_ui` 0.2.1 answers `bitcoin.node.configure`
  only from its backend, so an app asking from its view gets no answer
  ([bitcoind_ui README L87-L91][du-readme-intents]).
- **The person, not the role gate, is the boundary.** The core's `open_wallet`, `close_wallet`
  and `build_send` are ungated, `bitcoind_module` has no gate, the CLI is a confused deputy once
  enrolled, and the signer manager's `configure` is ungated. Nothing here signs without a person
  unless a signing unlock "without asking" covers the core (§5).
- The Signer app names the core, not the module that asked for a send.
- One open send per wallet. An unclaimed offer expires in 60 s; a shown one waits indefinitely.
- No coin control, no PSBT import or export, no multisig, no Bitcoin message signing (a Bitcoin
  request carries exactly one PSBT leg), no sweep of a foreign key.
- Kyoto gives no fee estimates and no mempool view: off signet, sends need an Electrum fee server
  or an explicit `feeRate`. Mainnet keeps a filter-header quorum of 3 however few peers are
  dialled, so a single own peer never meets it ([core README L1015-L1030][c-readme-notyet]).
- A restore without a birthday scans from the family's activation height: long under Kyoto.
- The backend's active network defaults to `mainnet`; headless opens get the `identifying` default
  without anyone choosing it.
- `bitcoind_module`: a start without Tor's SOCKS port broadcasts the ordinary way; pending private
  broadcasts are lost on a manual stop, unload or crash; `exposeRpc` is reachable by browser pages on
  the same machine ([bitcoind_ui README L56-L59][du-readme-expose]).
- Upstream wording lags the code: the core and backend READMEs still name the keys app's
  `keystore.accounts.open` intent for opens, and `bitcoin_wallet_ui`'s catalog description says the
  keystore handles "opening approval"; the app at `58d51e9` asks for the Signer app's
  `wallets.unlock` with `{ openHandle }` ([UI README L38-L42][u-readme-open]), from its backend
  through `intents_module`.
- Open: whether Basecamp loads the Signer app's backend (and so its auto-claim) before the person
  opens it; whether a remote `rpc` node operator can link the blocks the wallet reads to it.

## References (pinned)

[c-readme-open]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L3-L27
[c-readme-storage]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L28-L35
[c-readme-birthday]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L40-L58
[c-readme-authority]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L68-L104
[c-readme-kyoto-tor]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L204-L233
[c-readme-kyoto-bcast]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L296-L304
[c-readme-checks]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L403-L458
[c-readme-sends]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L460-L492
[c-readme-api]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L494-L534
[c-readme-callers]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L545-L548
[c-readme-spike4]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L977-L992
[c-readme-notyet]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L1015-L1030
[c-gate]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/gate.rs#L1-L49
[c-backend-only]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/engine.rs#L57-L59
[c-glue-gate]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/glue.rs#L113-L235
[c-glue-ipc]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/glue.rs#L420-L486
[c-manager]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/manager.rs#L57-L134
[c-engine-build]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/engine.rs#L926-L1214
[c-engine-sign]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/engine.rs#L963-L1073
[c-preview]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/send.rs#L168-L215
[c-routes-down]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/routes.rs#L261-L300
[b-readme-roles]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/README.md#L1-L34
[b-readme-upgrade]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/README.md#L36-L45
[b-readme-open]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/README.md#L47-L87
[b-readme-sends]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/README.md#L89-L136
[b-readme-data]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/README.md#L138-L164
[b-readme-switch]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/README.md#L166-L172
[b-readme-else]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/README.md#L203-L233
[b-gate]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/rust-lib/src/gate.rs#L162-L228
[b-gate-roles]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/rust-lib/src/gate.rs#L6-L143
[b-glue-trait]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/rust-lib/src/glue.rs#L27-L153
[b-glue-manager]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/rust-lib/src/glue.rs#L243-L246
[b-glue-default]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/rust-lib/src/glue.rs#L478-L481
[b-glue-send]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/rust-lib/src/glue.rs#L1534-L1600
[b-sends-one]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/rust-lib/src/sends.rs#L405-L417
[n-readme-top]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L1-L10
[n-readme-sources]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L12-L56
[n-readme-defaults]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L58-L88
[n-readme-toruse]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L122-L152
[n-readme-sends]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L154-L171
[n-readme-peers]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L208-L226
[n-gate]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/rust-lib/src/gate.rs#L1-L62
[n-glue-gate]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/rust-lib/src/glue.rs#L141-L217
[n-store-default]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/rust-lib/src/store.rs#L105-L107
[n-unrouted]: https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/rust-lib/src/node.rs#L320-L333
[d-readme-api]: https://github.com/logos-co/logos-bitcoind-module/blob/b791c5b3c88d327528dc69135bb9b14428f9307a/README.md#L1-L38
[d-readme-private]: https://github.com/logos-co/logos-bitcoind-module/blob/b791c5b3c88d327528dc69135bb9b14428f9307a/README.md#L79-L210
[d-readme-lost]: https://github.com/logos-co/logos-bitcoind-module/blob/b791c5b3c88d327528dc69135bb9b14428f9307a/README.md#L240-L264
[d-readme-expose]: https://github.com/logos-co/logos-bitcoind-module/blob/b791c5b3c88d327528dc69135bb9b14428f9307a/README.md#L270-L285
[d-impl-rpc]: https://github.com/logos-co/logos-bitcoind-module/blob/b791c5b3c88d327528dc69135bb9b14428f9307a/src/bitcoind_module_impl.h#L70-L74
[d-allowlist]: https://github.com/logos-co/logos-bitcoind-module/blob/b791c5b3c88d327528dc69135bb9b14428f9307a/src/rpc_allowlist.h#L1-L33
[du-readme-disk]: https://github.com/logos-co/logos-bitcoind-ui/blob/6d45080af1f1597b35272512b4baa6cf1923756f/README.md#L42-L44
[du-readme-expose]: https://github.com/logos-co/logos-bitcoind-ui/blob/6d45080af1f1597b35272512b4baa6cf1923756f/README.md#L56-L59
[du-readme-intents]: https://github.com/logos-co/logos-bitcoind-ui/blob/6d45080af1f1597b35272512b4baa6cf1923756f/README.md#L87-L91
[u-readme-open]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/README.md#L38-L42
[u-readme-secrets]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/README.md#L297-L303
[u-readme-backend]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/README.md#L318-L331
[u-readme-intents]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/README.md#L355-L366
[u-be-unlock]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/src/bitcoin_wallet_ui_backend.cpp#L1280-L1283
[u-be-approve]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/src/bitcoin_wallet_ui_backend.cpp#L1290-L1293
[l-glue-open]: https://github.com/logos-co/logos-bitcoin-wallet-cli/blob/6c00ae174f09585b5b2994e6d405abc1cad83581/rust-lib/src/glue.rs#L280-L300
[sm-specs-flow]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L17-L50
[sm-specs-configure]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L72-L94
[sm-specs-psbt]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L194-L225
[sm-specs-wallets]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L227-L265
[sm-specs-terms]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L348-L362
[sm-psbt]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/psbt.rs#L232-L287
[sm-gate-defaults]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/gate.rs#L4-L11
[tm-gate-app]: https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/gate.rs#L6-L8
[tu-readme-intents]: https://github.com/logos-co/logos-tor-ui/blob/16201030318ded491e2a1810103bcdaa1e65ae56/README.md#L54-L57
[su-autoack]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/src/evm_signer_ui_backend.cpp#L284-L522
[bc-policy]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L439-L482
