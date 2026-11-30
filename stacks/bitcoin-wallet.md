# Bitcoin wallet stack

**Pinned at:** Basecamp 0.3.2 (`f2fae63`); bitcoin_node_module 0.2.0 (`680bda0`), bitcoin_wallet_backend 0.2.0 (`207aca3`), bitcoin_wallet_cli 0.2.0 (`568d3a5`), bitcoin_wallet_core_module 0.2.0 (`e80fa5e`), bitcoin_wallet_ui 0.2.0 (`d73847a`), bitcoind_module 0.2.1 (`12f359e`), bitcoind_ui 0.2.0 (`b2b036a`).

Seven catalog packages. None is bundled in Basecamp 0.3.2: each comes from the default catalog
(`logos-co/logos-modules-release`), where all seven were first published on 2026-11-28, each
`0.2.0` except `bitcoind_module` `0.2.1`, with no earlier version listed. Every package ships for
`darwin-arm64`, `linux-amd64`, `linux-arm64` and `windows-x86_64`. Every claim below was read at the
commit pinned above, not at HEAD, and the links go to the source at that commit. **unverified** marks
anything not confirmed in code or docs; "from reading" marks code paths that were read but not run.

| catalog name | repo @ pinned commit |
|---|---|
| `bitcoin_wallet_core_module` | [logos-bitcoin-wallet-core-module@e80fa5e](https://github.com/logos-co/logos-bitcoin-wallet-core-module/tree/e80fa5e2b29a91320627333ed7e563a08f442f10) |
| `bitcoin_wallet_backend` | [logos-bitcoin-wallet-backend@207aca3](https://github.com/logos-co/logos-bitcoin-wallet-backend/tree/207aca3dcf4d51ddbbde990a3efb928cee517b23) |
| `bitcoin_node_module` | [logos-bitcoin-node-module@680bda0](https://github.com/logos-co/logos-bitcoin-node-module/tree/680bda0715d1da4377354e88aaee5933f292dc87) |
| `bitcoind_module` | [logos-bitcoind-module@12f359e](https://github.com/logos-co/logos-bitcoind-module/tree/12f359e087bec3a2b113ea6396dbbe263e35bcb5) |
| `bitcoind_ui` | [logos-bitcoind-ui@b2b036a](https://github.com/logos-co/logos-bitcoind-ui/tree/b2b036a4a1e15118590b30b8cf5a13bff63371d5) |
| `bitcoin_wallet_ui` | [logos-bitcoin-wallet-ui@d73847a](https://github.com/logos-co/logos-bitcoin-wallet-ui/tree/d73847a771b05c28a3c4a8410ba096b33b5f779d) |
| `bitcoin_wallet_cli` | [logos-bitcoin-wallet-cli@568d3a5](https://github.com/logos-co/logos-bitcoin-wallet-cli/tree/568d3a5d3f6eaf5734a5f148b6fc5d85b8635484) |
| (build input) | [logos-bitcoin-core-nix@bcd7a5f](https://github.com/logos-co/logos-bitcoin-core-nix/tree/bcd7a5f353193048bdf375b01d05bad570b2b7c5): Bitcoin Core 31.3 as `libbitcoind_c`, pinned by `bitcoind_module`'s `flake.lock` |

The stack leans on modules documented elsewhere, described here only as far as Bitcoin uses them:
the signing layer (`signer_manager_module` 0.2.1, `keystore_module` 0.2.1, the Signer app
`evm_signer_ui` 0.2.1 and `evm_signer_cli` 0.2.1, the keys app `evm_keystore_ui`, and the Keycard
signers) is in [evm-wallet.md](evm-wallet.md); `tor_module` (Arti) is in [platform.md](platform.md).
The engine is BDK: `bdk_wallet` 3.2.1, `bdk_electrum` 0.24.1, `bdk_kyoto` 0.19.0 and `bip157` 0.9.0
(five local patches each, not sent upstream), `bdk_bitcoind_rpc` 0.22.1 [core-intro].

## 1. Design in one paragraph

No Bitcoin module holds a private key. Keys live where the EVM wallet's do: in `keystore_module`
(phrases imported by the custodian-only `import_bitcoin`) or on a Keycard or Keycard Shell. Every
signature is made by that signer for `signer_manager_module`, which reads the PSBT, computes the
BIP143/BIP341 sighashes itself and verifies each signature against the account's xpub before anyone
can collect a result [sm-flow] [sm-psbt]. `bitcoin_wallet_core_module` (Rust) is a **watch-only** BDK
engine: a person opens a wallet for it in the Signer app, which hands it the public descriptors; it
keys its SQLCipher database with its own `data_key` from the signer manager; it syncs from one chain
authority (your node, else Kyoto's BIP157/158 filters, else Electrum headers) that every server
answer is checked against; it builds unsigned PSBTs; and it is the requester of every Bitcoin
signature [core-intro] [core-open] [core-authority]. `bitcoin_wallet_backend` (Rust) is the
coordinator every surface is meant to call: **one custodian role** (default `bitcoin_wallet_ui`, no
approver role), a wallet registry and send records sealed per seed, and a send state machine in which
**any named module may request a send, and a person approves the PSBT in the Signer app before it is
signed** [be-roles] [be-sends]. `bitcoin_node_module` keeps each network's sources and the Tor policy
(through `tor_module`, fail-closed) and takes changes only from the backend [node-callers];
`bitcoind_module` runs Bitcoin Core 31.3 in-process and serves an allowlisted RPC over IPC to every
caller [bd-rpc]. Two surfaces sit on the backend: `bitcoin_wallet_ui` (GUI, the custodian) and
`bitcoin_wallet_cli` (headless relay for `logosctl`). Unlike Monero, the review gates the signature,
not only the broadcast.

## 2. Modules

| module | type / interface | role | holds key material? | depends on (metadata.json) |
|---|---|---|---|---|
| [`bitcoin_wallet_core_module`](../modules/bitcoin_wallet_core_module/README.md) | core / cdylib (Rust) | BDK watch-only engine: opens, sync and chain authority, answer checks, PSBT building, approval requests, finalize and broadcast | **No private keys.** Holds the open wallet's descriptors (xpub) and its database key in memory; an encrypted database on disk | `signer_manager_module ~0.2.0` |
| [`bitcoin_wallet_backend`](../modules/bitcoin_wallet_backend/README.md) | core / cdylib (Rust) | custodian gate, wallet registry, send state machine, relays source settings | No. Takes no password; seals its own files under its own `data_key`s | `bitcoin_wallet_core_module ~0.2.0`, `bitcoin_node_module ~0.2.0`; interface dependency `wallets` (bound to `signer_manager_module`) |
| [`bitcoin_node_module`](../modules/bitcoin_node_module/README.md) | core / cdylib (Rust) | per-network sources (Kyoto, Electrum, your node), Tor policy, route table, Kyoto peer book, health probes | No. Stores a remote node's RPC credentials, readable only by the core | `tor_module ~0.2.0`; optional `bitcoind_module ~0.2.0` |
| [`bitcoind_module`](../modules/bitcoind_module/README.md) | core / universal (C++) | Bitcoin Core 31.3 in-process: per-network config, start, stop, status, allowlisted `rpc()`, private broadcast over Tor | No (`-disablewallet`) | none; optional `tor_module ~0.2.0` |
| [`bitcoin_wallet_ui`](../modules/bitcoin_wallet_ui/README.md) | ui_qml | the wallet GUI; default custodian; provides **no** intent | No: no password or secret crosses its `.rep` | `bitcoin_wallet_backend ~0.2.0`, `signer_manager_module ~0.2.0` (reads `roster`, `wallets`) |
| [`bitcoind_ui`](../modules/bitcoind_ui/README.md) | ui_qml | the Bitcoin Node app; provides `bitcoin.node.configure` (handoff) | No | `bitcoind_module ~0.2.0` |
| [`bitcoin_wallet_cli`](../modules/bitcoin_wallet_cli/README.md) | core / cdylib (Rust) | headless relay of backend methods for `logosctl`; emits `prompt` when a send awaits approval | No: never handles a password | `bitcoin_wallet_backend ~0.2.0` |

Canonical contracts: `modules/<name>/<name>.lidl`. As for the other Rust stacks, the derived `.lidl`
prints `depends []` even where `metadata.json` declares dependencies, and the cards do not show
optional dependencies; the `bitcoind_module` contract does print `optional_depends [tor_module]`. The
core also calls `bitcoin_node_module` (routes, credentials, peer reports) and `bitcoind_module`
(`rpc`) without declaring either; installing the backend pulls both in.

## 3. Dependencies and call direction

```mermaid
flowchart LR
  WUI["bitcoin_wallet_ui (ui_qml)<br/>default custodian"] -->|lp calls| BE["bitcoin_wallet_backend<br/>custodian gate, registry, sends"]
  CLI["bitcoin_wallet_cli (core)"] -->|lp calls| BE
  X["third-party module"] -->|"reads, request_send"| BE
  X -.->|"ungated core paths"| CORE
  BE --> CORE["bitcoin_wallet_core_module<br/>BDK watch-only, PSBTs<br/>no private keys"]
  BE --> NODE["bitcoin_node_module<br/>sources, routes, Tor policy"]
  CORE -->|"route_table, source_credentials"| NODE
  CORE -->|"request_open, request_approval, data_key"| SM["signer_manager_module<br/>no keys: sighashes, checks"]
  BE -->|"data_key (scopes wallets, sends)"| SM
  WUI -->|"roster, wallets"| SM
  SM -->|"sign (manager only)"| KS[("keystore_module<br/>seeds in vaults")]
  SM -.->|"sign"| KC[("keycard_module / keycard_shell_module<br/>keys on the device")]
  SIG["evm_signer_ui / evm_signer_cli<br/>approver"] -->|"acknowledge, approve, approve_access"| SM
  WUI == "wallets.unlock {openHandle}, evm.signing.approve {handle}" ==> SIG
  WUI == "bitcoin.node.configure" ==> DUI["bitcoind_ui"]
  DUI --> BD["bitcoind_module<br/>Bitcoin Core 31.3 in-process"]
  CORE -->|"rpc() over IPC, when your node is the source"| BD
  NODE -.->|"optional: local_node status"| BD
  NODE -->|"status: SOCKS port"| TOR["tor_module (Arti)"]
  BD -.->|"optional: SOCKS port for private sends"| TOR
  CORE ==>|"socks5h: Tor and onion routes"| TOR
  CORE ==>|"direct: Kyoto headers and filters (identifying), your LAN"| NET[("Bitcoin peers and servers")]
  TOR ==> NET
```

The Bitcoin wallet app also raises `evm.accounts.manage` (the keys app: create, restore, manage
accounts) and `tor.manage` (the Tor app) [ui-meta]. The core makes its own chain connections; the
node module supplies the route table and the proxy, and makes only address-free health probes of its
own [node-intro] [core-routes].

## 4. Trust boundaries

**Who holds what.**

| What | Where it lives | Who can get it |
|---|---|---|
| Private keys, phrases | `keystore_module` vaults, or a Keycard / Keycard Shell | Nobody in this stack. The manager hands the signer sighashes and gets signatures back [sm-flow] |
| Wallet password, card PIN | Typed into the Signer app, or a `@file` given to `evm_signer_cli` | No Bitcoin module takes one: a core unit test fails on a contract parameter named like one [core-api]; the UI's `.rep` carries no secret and CI refuses a PROP or SLOT named like one [ui-secrets]; the CLI "never handles a password" [cli-readme] |
| A wallet's seed key (the root of every module's data keys) | `signer_manager_module` memory, once the person unlocks the wallet in the Signer app | Each module gets only its own `HKDF-SHA256(seed key, "logos/data/v1", module ‖ 0 ‖ scope ‖ 0 ‖ generation)`, via `data_key` [sm-wallets] |
| Descriptors (xpub) | The core's memory while the wallet is open, from the approved open; `wallet.db` is SQLCipher under the core's data key | Core `descriptors()` is backend-only; backend `descriptors()` is custodian-only, a call result, never an event [be-api]. The manager's `accounts`/`roster` list no xpub [sm-api] |
| Remote node RPC credentials | `bitcoin_sources.json` in the node module's directory, owner-only (0600) plain JSON | Only the core, through `source_credentials`; `get_sources` says `hasCredentials` instead [node-sources] |
| Backend registry and send records | `wallets.sealed.json`, `sends.sealed.json`, sealed per seed (scopes `wallets`, `sends`) | The backend, while that seed is unlocked; the files name only seeds [be-data] |

**Caller identity.** The backend reads the host-pushed caller (`logos_rust_sdk::current_caller()`):
only a plain `Module(name)` can hold the custodian role or request a send, and the host anchor
(`logosctl`, the shell) is refused on purpose. `caller_identity()` →
`{ ok, kind, identity, custodians, rolesFile }` [be-gate]. The core and the node module do not use
roles: each admits a fixed caller on its gated paths (the core: `bitcoin_wallet_backend`; the node
module: the backend, and the core for routes, mismatch reports, credentials and peer reports) and
leaves every other method open [core-gate] [node-gate]. A `callers.json` in either module's
persistence directory widens that "for tests" (`{ "modules": [...], "allowHost": true }`); an
unreadable one admits nobody in the core and falls back to the defaults in the node module.
`bitcoind_module` and `bitcoin_wallet_cli` check no caller at all [bd-impl] [cli-glue].

**Backend role gate** [be-gate]:

| gate | methods | default holders |
|---|---|---|
| custodian | `configure`, `set_active_network`, `open_wallet`, `close_wallet`, `descriptors`, `set_birthday`, `set_gap_limit`, `receive_addresses`, `set_address_label`, `set_sources`, `set_source`, `set_proxy`, `set_tor_use`, `set_local_sends`, `set_own_peers`, `peer_list`, `clear_suspect`, `rebroadcast`, `abandon_send` | `["bitcoin_wallet_ui"]` |
| any named module | `request_send`, `request_fee_bump` | — |
| the requester or a custodian | `cancel_send` | — |
| ungated | `caller_identity`, `list_networks`, `list_wallets`, `job_status`, `wallet_status`, `balances`, `history`, `receive_address`, `current_address`, `fee_rates`, `address_valid`, `format_btc`, `parse_btc`, `sources`, `source_health`, `probe`, `exposure`, `send_status`, `list_sends` | — |

A refusal is exactly `{"ok":false,"error":"not authorized"}`. An unknown request id given to
`cancel_send` by a non-custodian is refused the same way, "so ids can't be probed", though
`list_sends` lists every id to anyone [be-cancel].

**`configure` is gated, total and persisted.** Unlike the EVM keystore, the signer manager and the
Monero backend, the Bitcoin backend's `configure({ custodians })` is **custodian-only**. It is total
(`{}` leaves nobody), refuses unknown keys (the singular `custodian`, and `approvers`: there is no
approver role here), and writes `roles.json` atomically before the new set takes effect. At load, no
`roles.json` means the default; an unreadable one means nobody [be-gate] [be-configure]. Because
`logosctl` is the host anchor, a headless operator enrols a module by writing `roles.json` (its path
is `caller_identity().rolesFile`) and running `logosctl module reload bitcoin_wallet_backend`
[be-roles].

**Approval belongs to the signer manager.** A Bitcoin send is approved on whichever surface the
signer manager's approver set names (default `evm_signer_ui`, the Signer app). The manager's own
`configure` is **ungated** "for now", total and, from reading its glue, kept in memory only; that gap
is the signing layer's, documented in [evm-wallet.md](evm-wallet.md) [sm-configure].

**When signing happens, and when review happens.** Review comes first:
1. The core builds an unsigned PSBT from confirmed coins and locks its inputs [core-sends].
2. Asked by the backend (`sign_and_broadcast`, backend-only), the core sends the manager
   `request_approval` with exactly one `psbt` leg, the wallet's `group` and its xpub, and the fixed
   purpose `"Bitcoin send"` (or `"Raise the fee of a Bitcoin send"`) [core-sign] [core-intent].
3. The manager refuses, before anything is shown, an input the wallet can't sign or one already
   signed, a script path, a segwit input without its previous transaction, a sighash other than ALL
   (or DEFAULT for taproot), a coin spent twice or a network mismatch. It checks change by deriving
   the key at the path the output claims and computes the fee itself [sm-psbt].
4. A person approves in the Signer app, which collects a password, a card PIN, or nothing when an
   unlock covers the request or a device asks on its own screen. Only then does the signer sign the
   sighashes, and the manager adds each signature only after it verifies [sm-flow].
5. The core collects the PSBT, copies only the signatures onto the PSBT it built after checking the
   unsigned transaction is the same, verifies every signature over sighashes it computes itself,
   finalizes, writes the signed transaction and a `broadcasting` record to its database, and only
   then broadcasts [core-sends].

The exception is an unlock the person grants with "without asking" terms: then a covered request
is signed as it arrives, unseen, announced by `signed_without_asking` and listed by
`unattended_signatures` [sm-terms]. Unlock terms name the **requesting module**, and every Bitcoin
signature is requested by `bitcoin_wallet_core_module`, so such an unlock would cover every send any
module asks the backend for (inferred; no Bitcoin module asks for an unlock, and whether the keys
app offers one for a Bitcoin account is **unverified**).

**What the person sees.** The Signer app shows the manager's own reading of the PSBT, and names the
requester the manager saw: for every Bitcoin send that is `bitcoin_wallet_core_module`, not the module
that called `request_send` (inferred from the intent the core builds [core-intent]; not seen on
screen). The Bitcoin wallet app does show "Requested by <module>" from the backend's
`send_status.requester` [ui-other-send].

**What a malicious (or buggy) co-loaded module can do today.** Basecamp 0.3.2 runs with
`--access-policy` off by default, so any loaded module may call any other; with `enforce`, a module
may call only what its `metadata.json` declares [bc-policy].
- **Read everything the backend leaves open:** balances, every history page (send rows name the
  addresses paid), `exposure`, and `list_sends` with each send's requester and txid. Through the core
  directly it can also read `utxos()`, which lists each confirmed coin's address and index.
- **Ask for sends** (`request_send`, `request_fee_bump`) as any named module. A person still has to
  approve the PSBT, but the request occupies the wallet's **one** open send until it settles
  (rejected, cancelled, or unclaimed for 60 s) [be-sends].
- **Call the core's ungated job kinds**, which bypass the backend's custodian gate (from reading;
  only `sign_and_broadcast`, `cancel_send`, `abandon_send`, `set_birthday` and `set_gap_limit` are
  backend-only [core-gate-kinds]):
  - `close_wallet` closes the person's wallet, without the backend's "withdraw open sends first,
    refused while one is going out" handling;
  - `open_wallet` closes the open wallet first, then asks the person, in the Signer app, to open
    another, with the core named as the requester [core-open-close];
  - `build_send` and `bump_fee` lock the coins they select, persistently, with no backend record,
    and `cancel_send` (which unlocks them) is backend-only; per the core README, a reopen releases
    the locks of previews that never reached `broadcasting` [core-sends] [core-build];
  - `rebroadcast` any transaction the wallet knows.
- **Drive `bitcoind_module`:** it checks no caller. Any module, or the host, can `configure` a
  network (turn `privateSends` off, set `proxy`, `addNodes`, `dataDir`, or `exposeRpc`, applied at the
  next start), `start`, `stop`, `resetData` (refused while a node runs), and call the allowlisted
  `rpc()`, including `sendrawtransaction` and `getpeerinfo` [bd-impl] [bd-rpc].
- **Drive `bitcoin_wallet_cli`,** which checks no caller: its `request_send`/`send` are recorded as
  `bitcoin_wallet_cli`'s, its `cancel_send` cancels the CLI's sends, and once an operator enrols the
  CLI as custodian it relays every custodian method for whoever calls it [cli-glue].
- **Take the approver role at the signer manager** (its `configure` is ungated). Per the manager's
  contract that lets it claim, show and reject Bitcoin requests and consent to opens of unlocked
  wallets (an approver's `approve_access` takes no password), which would hand it a wallet's
  descriptors through its own `request_open` (inferred from the contract [sm-open], not exercised).
  It cannot get a signature without the keystore password, the card's PIN, the device's own
  confirmation, or an unlock the person granted. See [evm-wallet.md](evm-wallet.md).

**What it cannot do.** Change sources, the proxy or Tor use (the node module takes changes only
from the backend, the backend only from a custodian, and both refuse while a wallet is open); read
the RPC credentials (core only); get a PSBT signed or broadcast through the core
(`sign_and_broadcast` is backend-only); change the backend's roles; or read another module's
encrypted data (`data_key` answers a module only its own keys) [node-gate] [be-gate] [sm-wallets].

**Compared with the other wallet stacks**

| | Bitcoin (this stack) | Monero 0.2.0 | EVM 0.2.x |
|---|---|---|---|
| Key holder | `keystore_module` or a Keycard, through `signer_manager_module` | `monero_wallet_core_module` | `keystore_module` or a Keycard, through `signer_manager_module` |
| Signing vs review | Signed after the person approves the PSBT in the Signer app | Signed when the preview is built; `confirm_send` governs broadcast ([interface](../modules/monero_wallet_backend/interface.rs)) | Signed after the person approves in the Signer app |
| Roles in the coordinator | custodian only, **gated** `configure`, persisted to `roles.json` | custodian + approver, **ungated** `configure` | (approval via the signer manager) |
| Third-party send needs | a named module's `request_send`; the person approves in the Signer app | the approver role, or a CLI operator | `tx_sender_module`; or QML `evm.transactions.send` to `eth_wallet_ui` |
| "Send this for me" intent | **none** (`bitcoin_wallet_ui` provides no intent) | none | `evm.transactions.send` |

## 5. Flows (backend API unless noted)

Every structured value crosses as a **JSON string**, `{ "ok": true, … }` or `{ "ok": false, "error" }`,
often with a `code`. Amounts are **decimal strings of satoshis**, each with a `…Btc` twin (eight
decimals) in replies; `format_btc` and `parse_btc` are exact, and `parse_btc` refuses more than eight
decimals. A busy core answers empty amounts (or `{ ok, busy }`), **never zero** [be-rest].
Signatures: [interface.rs](../modules/bitcoin_wallet_backend/interface.rs).

**Networks and families.** `list_networks()` → `{ ok, networks, active, pending }`: `mainnet`,
`testnet4`, `signet`, and `regtest` only when `regtest.json` sits in the backend's, the core's and the
node module's persistence directories. The backend's active network **defaults to `mainnet`**
[be-default-net] and is kept in `settings.json`. `set_active_network` (custodian) is refused with
`code` `wallet_open`, `send_open` or `busy`; while a close settles it queues the switch (`pending`)
and opens answer `busy` until it applies [be-switch]. Families: `bitcoin` (native segwit) and
`bitcoin_taproot` [be-open].

**Open** (custodian; the person decides in the Signer app) [be-open] [core-open]:
1. `open_wallet('{"group":"g_…"}')` reopens an account; `{"family":"bitcoin"}` lets the person pick,
   create or restore one. Optional `birthday` (a height or `"YYYY-MM-DD"`), `label`, `gapLimit`
   (20 to 1000). → `{ ok, jobId }`. `group` is any account id the signer manager lists for a
   Bitcoin family: a keystore group `g_…` or a device account `keycard-…` / `shell-…`.
2. The core asks the manager for an open (`request_open`, with the reason "The Bitcoin wallet opens
   it to sync, show the balance and prepare sends.") and shows `state: "awaiting_open"`,
   `openHandle: "sma_…"` in `wallet_status` [core-manager].
3. `bitcoin_wallet_ui` raises `wallets.unlock` with `{ openHandle }`. The Signer app unlocks the
   wallet if it is locked, then asks the person to allow the open [ui-askkeys]. (Both the backend
   and core READMEs name an older `keystore.accounts.open` intent here; the app at this commit raises
   `wallets.unlock`, which `evm_signer_ui` provides.) Headless: `evm_signer_cli opens`, `show_open`,
   `approve_open`.
4. The core fetches the grant (`group, family, chain, network, external, internal, fingerprint,
   seed`), builds the BDK wallet from the descriptors exactly as given, takes its database key from
   `data_key({ seed, scope: "wallet/<roster key>" })`, and opens the database. A seed still locked
   fails the open with `locked`. `job_status(jobId)` → `{ ok, jobId, kind, state:
   queued|running|done|failed|cancelled, result?, error? }`; the open result is `{ group, family,
   network, created, reset, fingerprint, birthday: { height, source }, needsBirthday, gapLimit }`
   [core-api].
5. `close_wallet()` (custodian) withdraws open sends first and is refused while one is going out.
   One wallet is open per core instance; an open waits on the person for at most 6 h, and an open
   nobody shows expires in the manager after 5 minutes [core-limits] [sm-open].

**Locked wallets.** Each seed is unlocked once per session in the Signer app. `list_wallets()` →
`{ ok, active, wallets: [{ group, seed, family, network, label, birthday, gapLimit, firstOpened,
lastOpened }], locked }` lists only wallets of unlocked seeds; `locked` counts the others. When the
manager locks a seed, its open wallet closes, a send awaiting approval is withdrawn (`no_wallet`),
and `wallets_changed(locked)` fires [be-data] [core-open].

**Sync and status.** `wallet_status()` → the core's status: `state:
no_wallet|awaiting_open|opening|syncing|ready|closing|failed`, `network`, `group`, `seed`, `family`,
`authority: { kind: local_node|kyoto|electrum_headers, height, tipAgeSecs, peers, asked, headers,
catchingUp, … }`, `synced`, `busy`, `needsBirthday`, `gapLimit`, `openHandle?`, `approvalHandle?`,
plus `syncPercent`, `activeNetwork`, `label` and `openSend`. `synced` is false without authority
progress or with a tip older than an hour; `asked` false means "not asked yet", not "none agrees"
[core-api]. Only the authority moves the wallet's chain, in this order: your node while enabled and
synced, then Kyoto, then the Electrum header chain; every header is checked (linkage, proof of work,
retarget rules, median time past), and every server answer is re-hashed and its merkle proof checked
against the authority's headers before it is applied, with failures marking the source suspect and
raising `source_alert` [core-authority] [core-checks].

**Balances.** `balances()` → `{ ok, busy, confirmed, waiting, unchecked, pending, sent, immature,
tooSmall: { count, sat }, beyondGap: { count, sat, confirmedSat } }` with `…Btc` twins. Coins found
past the gap limit are counted only in `beyondGap` but stay spendable (a send that spends them warns
`beyond_gap_inputs`) [be-open] [core-api]. The contract's description of `balances` omits
`unchecked`; the README and core include it.

**Receive.** `receive_address()` (ungated) → `{ ok, address, index, fresh, unused, gapLimit }`: a
fresh receive address, **or, once `unused` unused addresses reach the gap limit (20 by default), the
first unused one again with `fresh: false`**. `current_address()` → `{ ok, address, index }`, the
first unused one. `receive_addresses()` (custodian) lists revealed receive addresses with `used`,
`receivedSat` and the person's `label`; `set_address_label` (custodian) sets one [be-rest].

**Send** [be-sends] [be-request]:
1. `request_send('{"recipients":[{"address":"bc1…","amountBtc":"0.001"}],"target":"normal"}')` (any
   named module). Recipients: 1 to 100, each `{ address, amountSat | amountBtc }` (`amountSat` a
   decimal string or an integer, `amountBtc` a string, never both). An address may be a BIP21 URI,
   whose amount is used when none is given. Fee: `feeRate` (sat/vB, number or string, above 0 and at
   most 100,000) **or** `target` (`fast|normal|slow` or 1 to 1008 blocks); with neither and no fee
   estimate yet, the build fails. `sendMax: true` pays exactly one recipient everything spendable less
   the fee; `smallChangeToFee: true` gives change too small to spend to the fee. Each address is
   checked with the core first. → `{ ok, requestId: "s…" }`. **One open send per wallet**: a second
   is refused with "send sN is still open: one send at a time per wallet". Refused with `no wallet is
   open` unless the core is `syncing` or `ready`, and with `code: "locked"` while that seed's sends
   aren't read yet.
2. `preparing`: the core builds the PSBT (confirmed coins only) and locks its inputs.
3. `awaiting_approval`: `send_status` carries `approvalHandle: "smh_…"`, the manager's sub-state in
   `approval` (`offered`, `rendered`, `signing`, `settled`), and `summary: { kind, recipients, change,
   inputs, inputSat, feeSat, feeRate, vsize, totalSat, txid, replaces, warnings }` (with `…Btc`
   twins) [be-summary]. A ui_qml surface raises `evm.signing.approve {handle}`.
4. `committing`: approved, collected, checked and broadcast by the core.
5. Final: `sent`, `failed`, `cancelled` or `unknown`. `send_status(requestId)` → `{ ok, requestId,
   kind, state, requester, network, group, summary, approvalHandle, approval, txid, broadcast, via,
   error, errorCode, cancelling, createdAt, updatedAt }`; `broadcast` is `seen`, `requested` or
   `unknown` (through your node, `seen` only once its mempool has it) [be-status].

- **Expiry:** an offer nobody acknowledges within **60 s** expires in the manager; the send fails
  saying so and its inputs unlock. Once the Signer shows it, the person has no timeout (the core stops
  waiting after 6 h) [be-sends] [core-limits].
- **Coins changed:** if an input leaves the wallet's confirmed coins while the send waits, the send
  is withdrawn and fails (`coins_changed`).
- **Cancel:** `cancel_send(requestId)` (the requester or a custodian) withdraws the approval request
  and unlocks the inputs; refused once the transaction is going out.
- **Unknown:** the transaction may have left. `send_status` adds `offer: ["rebroadcast",
  "request_fee_bump", "abandon_send"]`; never pay again from other coins while it could still confirm.
  `rebroadcast` and `abandon_send({ txid })` are custodian-only. It moves to `sent` once a
  rebroadcast is seen, or once the history shows it confirmed on the authority's chain.
- **Fee bump:** `request_fee_bump('{"txid":"…","feeRate":12}')` (any named module) replaces an
  unconfirmed send of this wallet with RBF, approved like any send.
- **Error codes:** the core's `rejected`, `expired`, `cancelled`, `insufficient_funds`, `dust`,
  `no_route`, `not_sent`, `busy`, `refused`, `no_wallet`, `signer_unavailable`, `invalid`, `failed`;
  the backend's `coins_changed`, `core_lost`, `backend_restarted`. `dust` is an amount below the
  recipient's dust limit, which `address_valid(text)` gives as `dustSat` (294 sat native segwit, 330
  taproot and P2WSH, 540 P2SH, 546 legacy) [core-api].
- **Retention:** sends are written per seed to `sends.sealed.json` (no receipt, key or password); the
  newest 100 settled records are kept. After a restart an open send is reconciled with the core
  [be-sends] [be-keep].

**History.** `history(page)` → `{ ok, page, pageSize: 50, total, rows }`, newest first. Row:
`txid, intent: send|self|combine|fee_bump|receive, amountSat, amountBtc, feeSat, feeBtc, coins,
counterparties, height, blockHash, confirmations, time, state:
confirmed|waiting|unchecked|pending|sent|replaced, replaces, replacedBy, reportedBy, sendState,
broadcast, via, confirmedVia, beyondGap` [core-api]. `counterparties` lists the addresses paid on send
and fee-bump rows and is **empty on receive rows**: a row does not say which of the wallet's
addresses received [core-intent-rows].

**Birthday and gap limit** (custodian). `set_birthday({ date } | { height })` gives a restored wallet
a birthday and rescans from 288 blocks below it; refused if later than the wallet's first
transaction. `set_gap_limit({ gapLimit })`, 20 to 1000; a raise rescans from the birthday [be-open].

## 6. Using this stack from a third-party module

Assumes a core module (for example a Nim module using `lp_*`) plus a `ui_qml` front end. Per-language
calling is in [guides/calling-official-modules.md](../guides/calling-official-modules.md).

**Call target.** Call `bitcoin_wallet_backend`, never the core, for anything that changes state.
Arguments are positional; most take and return a JSON document inside a `tstr`, so parse the string,
then the document. Check `caller_identity()` once: it must report `kind: "module"` with your module's
name, or `request_send` is refused.

| Need | Call | Gate |
|---|---|---|
| Is a wallet open, on which network? | `wallet_status()`: `state` is `ready` or `syncing`; check `network`, `group`, `seed` | none |
| A receive address | `receive_address()`; check `fresh` | none |
| Balance | `balances()`; treat empty as "not read" | none |
| Incoming payments | `history(page)`; per address, see (c) | none |
| Send | `request_send` → person approves in the Signer app → poll `send_status` | any named module |
| Open, close, switch network, change sources | **not available to you** | custodian |

**(a) A wallet must already be open.** Opening is custodian-only, and `bitcoin_wallet_ui` provides
no intent, so a third party cannot ask the wallet app to open one; the person opens it in the
Bitcoin wallet app. The session is shared: one wallet per core instance, and the person closing or
switching ends yours. If the person's wallet is locked, your QML can raise `wallets.unlock {seeds}`
(provided by `evm_signer_ui`) to have them unlock it; that unlocks, it does not open [ui-askkeys].

**(b) Receive.** `receive_address()` reveals a new address per call until as many revealed
addresses as the gap limit (20 by default) stand unused; after that it returns the **same first
unused address** with `fresh: false`. If you issue one address per payment request, check `fresh`
and do not hand the same address to two payers; only the custodian can raise the gap limit.

**(c) Incoming payments.** There is no per-payment event. Use `balance_changed` (balances' shape,
when an amount changes), `wallet_state_changed` or `sync_progress` as a trigger and keep a polling
backstop. Receive rows in `history` carry `txid`, `amountSat`, `state` and `confirmations` but no
address. To match a payment to the address you issued, either read the core's `utxos()` directly
(ungated: each **confirmed, unspent** coin's `address`, `index`, `confirmations`; it needs
`bitcoin_wallet_core_module` in your dependencies under `enforce`) or have the custodian read
`receive_addresses()` (`used`, `receivedSat`) [core-utxos]. **Unconfirmed** incoming payments appear
only when a source fills the `pending` role: an Electrum server with History on, or your own node.
With the defaults (Kyoto, plus one Electrum server for fees with History off) a payment shows only
once it confirms; the wallet app says "Peers don't share payments before they confirm"
[node-routes] [ui-peers].

**(d) Send.**
1. `request_send(...)` → `{ requestId }`. Expect "send sN is still open" while the person (or another
   module) has a send open; it is one per wallet.
2. Poll `send_status(requestId)` (or subscribe to `send_status_changed(request_id, state)`) until
   `state` is `awaiting_approval` and `approvalHandle` is set.
3. From your QML: `logos.request("evm.signing.approve", { handle: approvalHandle }, cb)`. Declare
   `"uses": [{"intent": "evm.signing.approve"}]` (objects, not strings) in the ui_qml
   `metadata.json`. Treat `cb` as advisory; `send_status` settles the send [bc-intents].
   - `unavailable`: no Signer app installed; the person can still open it by hand, but an unclaimed
     offer **expires in 60 s** and the send fails.
   - If the Bitcoin wallet app is open with no send of its own on screen, it adopts yours and shows
     "A send another app asked for is waiting" and "Requested by <your module>", with a button to
     open the Signer app. It raises the Signer intent automatically only for its own sends
     [ui-other-send] [ui-adopt].
   - Headless: `bitcoin_wallet_cli` emits `prompt(requestId, text)` for every send awaiting
     approval, yours included, and an operator approves with `evm_signer_cli show smh_…` then
     `approve smh_… <bundle_id> @pwfile` (or `confirm` with no secret) [cli-readme].
4. Poll until `sent`, `failed`, `cancelled` or `unknown`. Handle `unknown` as "possibly broadcast":
   never retry from other coins; a custodian can rebroadcast, bump or abandon.
5. `cancel_send(requestId)` as soon as you give up, so you don't hold the wallet's only send slot.

**Events** (backend, snake_case): `wallet_state_changed(payload)`, `sync_progress(payload)` `{ state,
network, walletTip, authorityHeight, tipAgeSecs, percent, synced, headers }`, `balance_changed(payload)`,
`send_status_changed(request_id, state)`, `job_finished(job_id, state)`, `source_alert(payload)`,
`wallets_changed(locked)`. Core events are camelCase (`walletStateChanged`, `jobFinished`,
`sourceAlert`, `walletsChanged`).

**Timeouts and limits**

| What | Value | Source |
|---|---|---|
| Unclaimed approval offer | 60 s, then the send fails | [be-sends] |
| Claimed approval | no timeout on the person; the core gives up after 6 h | [core-limits] |
| Open request nobody shows | 5 min in the manager; the core waits at most 6 h | [sm-open] [core-limits] |
| Open sends | one per wallet | [be-request] |
| Pending approvals in the manager | 4 per requester, 16 in all; every Bitcoin send's requester is the core | [sm-intent] |
| Approval intent size | 64 KiB ("the transaction is too large to ask for approval") | [core-sign] |
| Recipients per send | 1 to 100 | [be-request] |
| Backend's calls to core / node | 6 s reads, 8 s writes, 17 s probes | [be-timeouts] |
| Core reads | wait at most 750 ms on the wallet, then answer busy | [core-api] |
| `probe` | answers within 15 s | [node-health] |
| Settled send records kept | 100 | [be-keep] |
| History page | 50 rows | [core-history] |

**metadata.json.** Core module: `"dependencies": [{"name": "bitcoin_wallet_backend", "version":
"~0.2.0"}]` (pulls the core and the node module). Add `bitcoin_wallet_core_module` only if you read
it directly (`utxos`), as `--access-policy enforce` requires. The backend does **not** pull
`bitcoin_wallet_ui`, the signer manager's approver UI, or `bitcoind_module`: without the wallet app
the default custodian is absent and nobody can open a wallet until `roles.json` names someone.
ui_qml: `"uses": [{"intent": "evm.signing.approve"}]`, plus `{"intent": "wallets.unlock"}` if you
prompt an unlock.

## 7. Configuration & persistence

- **Sources** (node module, per network; changed only through the backend's custodian methods, and
  refused while a wallet is open) [node-sources]: `kyoto` (`p2p://peer-list`: chain,
  history through block filters, broadcast; the relay floor as fee), `electrum` (`ssl://host:port`,
  or `tcp://` only for onion services and your own network: history and pending when `history` is on,
  fees, tip checks, the chain only when Kyoto and your node are off), `rpc` (your Bitcoin Core at an
  address, `https://`, or `http://` for onion and your network; optional HTTP basic auth) and `local`
  (`logos://bitcoind_module`). At most one node (`local` or `rpc`) is on; while it is, the wallet asks
  it alone. Esplora is no longer a source kind. `certSha256` pins a TLS server's end-entity
  certificate.
- **Defaults** (`init_defaults`, field by field) [node-defaults]: Kyoto on, and one Electrum server for
  fees only (History off): Blockstream's Electrum onion on mainnet, an Electrum onion service on
  testnet4, none on signet (Kyoto alone, relay floor as fee). Other servers ship off.
- **Tor** [node-tor] [core-routes]: `set_proxy` takes `tor` (the default: `tor_module`'s SOCKS port,
  followed as it moves) or `socks5h://host:port` of your own. Each source has its own `tor` switch, on
  by default. **Fail-closed:** a source routed through Tor with no Tor route is down; it never falls
  back to a direct connection. Tor and onion routes carry SOCKS credentials per server, so each
  server gets its own circuit. **Use Tor for**, per network: `all` (every connection through Tor),
  `identifying` (the default: servers over Tor, while Kyoto takes headers, filter headers and
  filters **directly from clearnet peers** and fetches matched blocks and sends transactions over
  Tor, one short onion connection each) or `none` (everything direct; onion sources unrouted). The
  app asks once per network, before an account there. An upgrade never weakens a stored setting.
- **Payments with your own node** [node-sends]: `set_local_sends` picks `servers` (public Electrum
  servers over Tor) or `node`. Until picked, payments go through the node in Logos when it sends
  privately (its status says `privateSends` `on` or `proxy` while it runs that network; otherwise its
  settings ask for private sends or a proxy), else through the servers; your node at an address
  always uses the servers.
- **bitcoind_module** (`configure(network, {…})` merges; unknown keys and wrong types refused;
  applied at the next start) [bd-settings]: `dataDir` (`<instance>/<network>`), `pruneMiB` (2048
  mainnet, 550 elsewhere; 0 keeps every block), `dbcacheMiB`, `maxMempoolMiB` (300), `proxy`,
  `privateSends` (true, false on regtest), `logCategories`, `addNodes` (≤ 8), `exposeRpc` (false).
  Every start passes `-blockfilterindex=1 -disablewallet -persistmempool=0 -listen=0 -noconf`.
  - **Private sends** [bd-private]: with `privateSends` and no `proxy`, the node gets
    `-onion=<tor_module's SOCKS> -privatebroadcast`: its own transactions go out over Tor, each to 3
    fresh peers, while the node **syncs over clearnet**. With `proxy`, `-proxy -onlynet=onion
    -privatebroadcast`: everything through the proxy. If Tor has no SOCKS port **at start**, the node
    starts without private broadcast and sends the ordinary way (`privateSends: "unavailable"`); if
    the port closes **after** start, private broadcasts wait (`waiting`) and none goes out directly
    [bd-status].
  - **`exposeRpc`** opens Core's HTTP RPC on 127.0.0.1 (8332, 48332, 38332, 18443) with cookie auth
    and the same method allowlist; the Bitcoin Node app warns it is reachable by any program on the
    computer and by web pages in a browser on it. The wallet never needs it [bd-expose] [bdui-readme].
- **Files** (each under that module's instance persistence path inside Basecamp's `module_data/`;
  exact subpath **unverified**):
  - backend: `roles.json`, `settings.json` (`activeNetwork`), `wallets.sealed.json`,
    `sends.sealed.json` (0600, sealed per seed; earlier plaintext `wallets.json`/`sends.json` are
    removed unread) [be-data];
  - core: `core.log`; `headers/<network>.db`, a plain SQLite header store shared by every wallet on
    the network, which shows that the person uses that network, how far and when it synced, and the
    lowest checkpoint a wallet starts from; `wallets/<network>/w_<32 hex>/wallet.json` (the seed, and a
    box sealed under the core's `wallets` key) and `wallet.db` (SQLCipher: BDK's tables, held
    anchors, exposure, suspects, send records, gap limit, address labels) [core-headers]
    [core-persist];
  - node module: `bitcoin_sources.json` (credentials included, owner-only), `kyoto_peers_<network>.json`,
    `kyoto_clearnet_peers_<network>.json` [node-peers];
  - bitcoind: `bitcoind.json`, the data directories, `bitcoind-state.json`, `tor-follow.log`,
    `unload.log` [bd-settings].

## 8. Gotchas and open questions

- **The core's state-changing job kinds are open to any module** (§4): `close_wallet`,
  `open_wallet` (which closes the open wallet first), `build_send` / `bump_fee` (which lock coins)
  and `rebroadcast`. Only five kinds are backend-only. From reading; not exercised.
- **`bitcoind_module` has no caller gate**: any co-loaded module or `logosctl` can reconfigure,
  stop or start the in-process node, or broadcast through its `rpc()`.
- **The Signer app names the core, not your module**, as the requester of every Bitcoin send, and
  the purpose is a fixed "Bitcoin send" (inferred from the intent the core builds). Only the Bitcoin
  wallet app shows the real requester.
- **No third-party approval path without QML or an operator.** A core module alone cannot raise
  `evm.signing.approve`; an unclaimed offer fails after 60 s and meanwhile holds the wallet's one
  send slot.
- **Address reuse past the gap limit:** `receive_address` repeats the first unused address once
  the gap limit's worth (20 by default) stand unused (§6 b).
- **Unconfirmed incoming payments are invisible** with the default sources (§6 c).
- **`identifying`**, the default, takes Kyoto's headers and filters over clearnet, so those peers
  see this computer's IP address; filters are matched on this computer and matched blocks and sends
  go over Tor. The in-process node also syncs over clearnet by default, and if Tor has no SOCKS port
  when it starts, it broadcasts the ordinary way until Tor opens one and the module restarts it
  [bd-status].
- **The backend's default network is `mainnet`**, until a custodian switches it.
- **Doc drift at the pinned commits:** the backend and core READMEs say the app raises
  `keystore.accounts.open` for an open; the app raises `wallets.unlock {openHandle}`. The backend's
  `balances` description omits `unchecked`.
- **Undeclared dependencies:** the core calls `bitcoin_node_module` and `bitcoind_module` but its
  `metadata.json` declares only `signer_manager_module`, and the backend reaches the manager through
  an interface dependency. Whether `--access-policy enforce` admits those calls is **unverified**.
- From the core README's "Not yet": an unload can't reach the manager, so it skips `close_account`;
  the grant ends when the manager restarts or the wallet is opened again. The header chain is held
  in memory (about 144 bytes a header). Mainnet and signet keep a Kyoto quorum of 3 and 2 peers, so a
  single peer of your own never meets it there [core-notyet].
- `callers.json` in the core's or node module's persistence directory widens their gates, including
  to the host anchor (`allowHost`); it is meant for tests.
- Open: whether the keys app lets a person grant an unattended ("without asking") unlock for a
  Bitcoin account, which would cover every send any module requests; the exact `module_data/` subpath
  per module instance; whether the `originModule` given to `lp_client_create` from Nim yields
  `Module{<your module>}` at the backend.

## References (pinned)

[core-intro]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L1-L7
[core-open]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L9-L39
[core-authority]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L68-L125
[core-checks]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L403-L458
[core-sends]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L460-L493
[core-api]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L494-L548
[core-routes]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L550-L602
[core-headers]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L603-L642
[core-persist]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L643-L662
[core-notyet]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L1015-L1031
[core-gate]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/gate.rs#L1-L49
[core-gate-kinds]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/engine.rs#L56-L59
[core-limits]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/engine.rs#L48-L55
[core-open-close]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/engine.rs#L470-L480
[core-build]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/engine.rs#L926-L939
[core-sign]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/engine.rs#L991-L1011
[core-history]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/engine.rs#L1390-L1391
[core-manager]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/manager.rs#L57-L64
[core-intent]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/manager.rs#L132-L134
[core-utxos]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/wallet.rs#L532-L553
[core-intent-rows]: https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/intent.rs#L46-L74
[be-roles]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/README.md#L1-L32
[be-open]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/README.md#L34-L74
[be-sends]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/README.md#L76-L123
[be-data]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/README.md#L125-L151
[be-switch]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/README.md#L153-L159
[be-rest]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/README.md#L190-L220
[be-gate]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/gate.rs#L96-L198
[be-api]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/glue.rs#L28-L160
[be-timeouts]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/glue.rs#L180-L184
[be-default-net]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/glue.rs#L474-L480
[be-configure]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/glue.rs#L1115-L1131
[be-cancel]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/glue.rs#L1581-L1600
[be-request]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/request.rs#L175-L242
[be-keep]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/sends.rs#L249
[be-status]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/sends.rs#L806-L827
[be-summary]: https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/sends.rs#L1011-L1035
[node-intro]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L1-L10
[node-sources]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L12-L56
[node-defaults]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L58-L88
[node-tor]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L111-L152
[node-sends]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L154-L171
[node-routes]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L173-L206
[node-peers]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L208-L269
[node-health]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L271-L283
[node-callers]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/README.md#L285-L294
[node-gate]: https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/rust-lib/src/gate.rs#L1-L63
[bd-rpc]: https://github.com/logos-co/logos-bitcoind-module/blob/12f359e087bec3a2b113ea6396dbbe263e35bcb5/README.md#L57-L77
[bd-settings]: https://github.com/logos-co/logos-bitcoind-module/blob/12f359e087bec3a2b113ea6396dbbe263e35bcb5/README.md#L79-L104
[bd-private]: https://github.com/logos-co/logos-bitcoind-module/blob/12f359e087bec3a2b113ea6396dbbe263e35bcb5/README.md#L106-L198
[bd-status]: https://github.com/logos-co/logos-bitcoind-module/blob/12f359e087bec3a2b113ea6396dbbe263e35bcb5/README.md#L200-L238
[bd-expose]: https://github.com/logos-co/logos-bitcoind-module/blob/12f359e087bec3a2b113ea6396dbbe263e35bcb5/README.md#L270-L285
[bd-impl]: https://github.com/logos-co/logos-bitcoind-module/blob/12f359e087bec3a2b113ea6396dbbe263e35bcb5/src/bitcoind_module_impl.h#L22-L83
[bdui-readme]: https://github.com/logos-co/logos-bitcoind-ui/blob/b2b036a4a1e15118590b30b8cf5a13bff63371d5/README.md#L56-L68
[ui-meta]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/d73847a771b05c28a3c4a8410ba096b33b5f779d/metadata.json#L25-L46
[ui-secrets]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/d73847a771b05c28a3c4a8410ba096b33b5f779d/README.md#L297-L303
[ui-askkeys]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/d73847a771b05c28a3c4a8410ba096b33b5f779d/qml/BitcoinWalletView.qml#L702-L733
[ui-other-send]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/d73847a771b05c28a3c4a8410ba096b33b5f779d/qml/BitcoinWalletView.qml#L660-L687
[ui-adopt]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/d73847a771b05c28a3c4a8410ba096b33b5f779d/src/bitcoin_wallet_ui_backend.cpp#L122-L131
[ui-peers]: https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/d73847a771b05c28a3c4a8410ba096b33b5f779d/qml/BitcoinWalletView.qml#L2514
[cli-readme]: https://github.com/logos-co/logos-bitcoin-wallet-cli/blob/568d3a5d3f6eaf5734a5f148b6fc5d85b8635484/README.md#L1-L66
[cli-glue]: https://github.com/logos-co/logos-bitcoin-wallet-cli/blob/568d3a5d3f6eaf5734a5f148b6fc5d85b8635484/rust-lib/src/glue.rs
[sm-flow]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L17-L49
[sm-configure]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L51-L91
[sm-api]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L93-L144
[sm-intent]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L191-L204
[sm-psbt]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L206-L222
[sm-wallets]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L224-L297
[sm-open]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L299-L343
[sm-terms]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L345-L359
[bc-policy]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/README.md#L212-L258
[bc-intents]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md#L158-L178

The link definitions above are invisible when rendered; each bracketed tag in the prose is a
clickable permalink. Tag prefixes map to repositories and commits as follows:

| tag | target |
|---|---|
| core-* | `logos-co/logos-bitcoin-wallet-core-module@e80fa5e` (`README.md`, `rust-lib/src/{gate,engine,manager,wallet,intent}.rs`) |
| be-* | `logos-co/logos-bitcoin-wallet-backend@207aca3` (`README.md`, `rust-lib/src/{gate,glue,request,sends}.rs`) |
| node-* | `logos-co/logos-bitcoin-node-module@680bda0` (`README.md`, `rust-lib/src/gate.rs`) |
| bd-* / bdui-* | `logos-co/logos-bitcoind-module@12f359e`, `logos-co/logos-bitcoind-ui@b2b036a` |
| ui-* / cli-* | `logos-co/logos-bitcoin-wallet-ui@d73847a`, `logos-co/logos-bitcoin-wallet-cli@568d3a5` |
| sm-* | `logos-co/logos-signer-manager-module@152c96d` (`docs/specs.md`) |
| bc-* | `logos-co/logos-basecamp@f2fae63` (tag `0.3.2`) |
