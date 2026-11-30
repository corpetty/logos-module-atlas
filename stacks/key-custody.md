# Key custody across chains

Pinned at Basecamp **0.3.2**, catalog index 2026-11-30. This page summarizes the
evidence in [evm-wallet.md](evm-wallet.md), [bitcoin-wallet.md](bitcoin-wallet.md),
[monero-wallet.md](monero-wallet.md), [zcash-wallet.md](zcash-wallet.md) and
[blockchain-lez.md](blockchain-lez.md). Those pages carry the permalinks, so follow
them before relying on a detail.

Read this before using the official wallet modules (EVM, Bitcoin, Monero, Zcash, LEZ) as the
key-management backend of another module (the motivating case is Muster).

## What exists

| Chain | Key holder (the only module with secrets) | Coordinator a caller should use | Human approval surface | Headless approval | Ships in 0.3.2 |
|---|---|---|---|---|---|
| Ethereum / EVM | [`keystore_module`](../modules/keystore_module/README.md) (scrypt vaults, BIP39/32 HD, secp256k1), or a Keycard through [`keycard_module`](../modules/keycard_module/README.md) / [`keycard_shell_module`](../modules/keycard_shell_module/README.md). The keyless [`signer_manager_module`](../modules/signer_manager_module/README.md) routes every request to the account's signer | [`tx_sender_module`](../modules/tx_sender_module/README.md) for transactions; `signer_manager_module.request_approval` for messages, EIP-712 and digests | [`evm_signer_ui`](../modules/evm_signer_ui/README.md) (intent `evm.signing.approve`; `wallets.unlock` for a locked wallet) | [`evm_signer_cli`](../modules/evm_signer_cli/README.md) + an operator | catalog, 0.2.x |
| Bitcoin | The same `keystore_module` or Keycard signers, through the same `signer_manager_module`. The wallet core only ever holds descriptors (xpubs) | [`bitcoin_wallet_backend`](../modules/bitcoin_wallet_backend/README.md) (`request_send` → `send_status`) | `evm_signer_ui` (intent `evm.signing.approve {handle: approvalHandle}`) | `evm_signer_cli` + an operator; [`bitcoin_wallet_cli`](../modules/bitcoin_wallet_cli/README.md) emits a prompt per send | catalog, 0.2.x (2026-11-28) |
| Monero | [`monero_wallet_core_module`](../modules/monero_wallet_core_module/README.md): wallet2 via monero_c | [`monero_wallet_backend`](../modules/monero_wallet_backend/README.md) (`prepare_send` → `confirm_send`) | [`monero_wallet_ui`](../modules/monero_wallet_ui/README.md) (default approver; no "review this send" intent) | [`monero_wallet_cli`](../modules/monero_wallet_cli/README.md) | catalog, 0.2.0 |
| Zcash | [`zcash_wallet_core_module`](../modules/zcash_wallet_core_module/README.md): librustzcash; recovery phrase and database key sealed under the wallet password | [`zcash_wallet_backend`](../modules/zcash_wallet_backend/README.md) (`prepare_send` → `approve_send`) | [`zcash_wallet_ui`](../modules/zcash_wallet_ui/README.md) (default approver; when running with a wallet open, reviews another module's pending send, no intent needed) | [`zcash_wallet_cli`](../modules/zcash_wallet_cli/README.md), password as an `@file` | catalog, 0.2.0 (2026-11-28) |
| LEZ | [`lez_core`](../modules/lez_core/README.md): BIP39 key tree, **stored unencrypted** (`password` ignored upstream, in 0.5.x and in the legacy 0.4.3) | `lez_core` directly. One wallet per process, shared by every caller, including the DEX, token and oracle modules, which only sign through it | **none**: no consent step; every spending method is ungated | n/a | catalog |

## Two custody models

The four wallets now come in two shapes. Learn which one you are calling.

- **A shared signer (EVM and Bitcoin).** Keys live in one signer (`keystore_module`, or a Keycard
  through `keycard_module` / `keycard_shell_module`). `signer_manager_module` holds no keys: it takes
  signature requests from wallet modules, shows them in the Signer app (`evm_signer_ui`), has the
  account's signer sign, and verifies the result. A wallet is unlocked once per session in the Signer
  app and is locked again after every restart, unless its rule makes it always unlocked. The Bitcoin wallet core asks the manager to open a wallet
  and gets descriptors back, never keys. One account can be held by several signers.
- **A wallet that holds its own keys (Monero and Zcash).** One engine module holds the seed and
  signs; a backend coordinator gates it by role; the wallet password travels to the engine as a plain
  argument. Neither uses the signer manager or the keystore.

## The shared pattern

All four wallet stacks follow the same pattern.

1. **One module holds secrets, and nothing hands out a raw key.** The keystore returns no raw private
   key (a custodian with the password can export encrypted keystore JSON or read a kept phrase); a
   Keycard never lets its key leave the card; the Bitcoin core gets only descriptors. The
   Monero core never returns the spend key and reveals the seed or view key only on a password
   re-check. The Zcash core reveals the phrase or viewing key only to the custodian.
2. **Roles, not ACLs.** A coordinator gates its methods by role:
   - a *custodian* manages wallets: on EVM it creates, imports, exports and deletes accounts (the
     keys app); on Monero and Zcash it creates, restores, opens and reveals; on Bitcoin, whose keys
     are made in the keys app, it opens wallets and sets the network and sources;
   - an *approver* answers pending requests;
   - any *named module* may ask;
   - reads are open to anyone.

   The default holders are the official UIs. `configure` sets the roles, and it is **total** (a role
   you don't name is held by nobody) everywhere. How it is guarded differs:

   | Module | Who may call `configure` | Survives a restart? |
   |---|---|---|
   | `signer_manager_module` (`{approvers, custodians, signers}`) | anyone | no, in memory |
   | `keystore_module` (`{approvers, custodians, managers}`) | anyone | no, in memory |
   | `bitcoin_wallet_backend` (custodian only; no approver role) | the custodian | yes, `roles.json` |
   | `zcash_wallet_backend` | the custodian | yes, `roles.json` |
   | `monero_wallet_backend` | anyone (upstream calls it "deferred, not refuted") | in memory; a persistent `roles.json` is also read |

   On EVM, headless approval needs only the manager's `configure` (name `evm_signer_cli` as an
   approver); the keystore's `configure` is needed only to enrol `evm_keystore_cli` as custodian. Both
   reset on restart. On Bitcoin and Zcash a missing `roles.json` means the defaults and an unreadable one
   means nobody holds a role; to enrol a headless custodian, write `roles.json` and reload the module.
3. **The runtime attests the caller, not the arguments.**
   `logos_rust_sdk::current_caller()` gives one of
   `Unknown | HostAnchor | Module{name} | Derived{parent,leaf} | Operator{name}`.
   Only a plain `Module{name}` can request or hold a role. `HostAnchor` (`logosctl`,
   the shell, `core`) is refused on purpose, so you **cannot approve from `logosctl call`
   directly**; you go through the `*_cli` relay modules. The coordinators expose
   `caller_identity()`. Call it from your own module first to check what you
   authenticate as.
4. **Asynchronous, with a human in the loop.** A request returns a handle (on EVM also a one-time
   receipt) or a request id immediately, never a result. You poll a status method until it reports
   final. Events exist but don't cover every terminal state, so poll anyway.
5. **Intents, not module calls, put a human in front of a request.** Only `ui_qml`
   code can raise intents (`logos.request(...)`). A core module has to pass the handle
   up to its own QML. Declare intents in the UI's `metadata.json` as **objects**
   (`"uses": [{"intent": "evm.signing.approve"}]`). A bare string array is silently
   ignored and every request fails with `not_declared`. Unlock hand-offs:
   `wallets.unlock` (EVM and Bitcoin, in `evm_signer_ui`), `monero.wallet.unlock {wallet}`,
   `zcash.wallet.unlock {wallet}`.

## Where they differ

| | EVM | Bitcoin | Monero | Zcash |
|---|---|---|---|---|
| When signing happens | When the person approves in the Signer app, or **unseen** inside an account unlock granted with `confirm: false` | After approval in the Signer app. The manager checks the PSBT (change path, fee) first; the core checks the signed transaction is the one it built before broadcasting | When the preview is **built**. Review gates the broadcast, not the signature | At `approve_send`: the proposal is built without keys; approval unseals, proves, signs and broadcasts |
| Who sees the password | Typed into the Signer app; passes through the signer manager to the keystore. A Keycard PIN passes through `keycard_module` to the card. The approver learns only a count | Same as EVM | Passed as a plain argument UI → backend → core. Anyone acting as custodian handles it | Passed as a plain argument UI → backend → core (zeroized, never cached) |
| Can a third party trigger a human review? | Yes: `evm.signing.approve {handle}` opens the Signer | Yes: `evm.signing.approve {handle: approvalHandle}` from `send_status`. The Signer shows the wallet core as requester (inferred); only the Bitcoin wallet app shows "Requested by <module>" | **No.** The GUI follows only the sends it started. A third party's `prepare_send` sits unseen until it expires (120 s) and blocks the single global send slot | Yes, without an intent: a running `zcash_wallet_ui` with a wallet open and no send of its own on screen adopts it and shows "Requested by <module>". Otherwise the preview can expire unseen after 120 s |
| Can a third party create or open wallets? | No (custodian only). Hand off with `evm.accounts.manage` | No: opening is custodian-only and the wallet app offers no intent for it; `wallets.unlock` only unlocks | No (custodian only). Unlock hand-off: `monero.wallet.unlock {wallet}` | No (custodian only). Unlock hand-off: `zcash.wallet.unlock {wallet}` |
| Fresh receive address per request | Not without the custodian role | Yes: `receive_address()` is ungated, but after 20 unused addresses it returns the same one (`fresh: false`) | Yes: `create_subaddress` is ungated | Needs a role: `new_address()` is custodian-or-approver |
| Incoming-payment signal | Not in scope (no indexer; `tx_sender` history covers only its own sends) | No event; poll `history`, whose receive rows don't name the receiving address. With the default sources unconfirmed payments are invisible | No event. Poll `history()` and match the subaddress | No event; poll `history`, whose receive rows don't name the receiving address. Match by memo or amount |
| Concurrency limits | 4 pending approvals per requester, 16 in all | One open send per wallet; every Bitcoin send counts against the core's 4 approvals in the manager | One open wallet per instance and one send in flight globally | One open wallet per instance and one send open at a time |
| Expiry | 60 s if no approver (the Signer app) claims it; no deadline once claimed | 60 s unclaimed; once claimed none on the person (the core gives up after 6 h) | Preview expires after 120 s | Preview expires after 120 s |

## LEZ is different: no custody boundary at all

`lez_core` has none of the shared pattern above. There are no roles, no approval and
no per-caller scope. Any module that can reach it can spend from the shared wallet
(`transfer_*`, `send_generic_*`, `bridge_withdraw`), and even
`--access-policy enforce` only requires that the module *declares* `lez_core`; the DEX, token and oracle packages
([`amm_module`](../modules/amm_module/README.md), [`token_module`](../modules/token_module/README.md), [`oracle_module`](../modules/oracle_module/README.md)) do, so each
holds that authority, but none is a key holder: they build transactions and submit them through `lez_core` with public accounts only. Keys
sit in a plain-JSON `storage.json`. There is one open wallet per process, and it may
be the user's LEZ Wallet UI wallet. So **probe before you open**: if
`get_sequencer_addr()` or `list_accounts()` is non-empty, a wallet is already open.
An "`open()` failed, so `create_new()`" fallback silently operates on someone
else's wallet. Proving calls take minutes, so use `lp_invoke_async` rather than the
20 s default timeout. Details and the full checklist:
[blockchain-lez.md → Using `lez_core` from another module](blockchain-lez.md#using-lez_core-from-another-module).
The catalog still has two `lez_core` lines that one install cannot serve: the wallet UI wants `>=0.5.1`,
the DEX, token and oracle modules exactly `0.4.3`. Pin the line you mean
([blockchain-lez.md → The LEZ split](blockchain-lez.md#the-lez-split-lez_core-043-vs-05x)).
A `lez_core` 0.8.0 for LEZ v0.4.1 was merged into the catalog repo on 2026-11-30 but not yet
published ([gaps.md § Token](../gaps.md#token-lez-program)); re-check this section when it lands.

## Security posture you are inheriting

The role gates separate the **honest** surfaces. They are **not a boundary against
other loaded modules**:

- Basecamp 0.3.2 runs with `--access-policy` **off by default**, so any loaded module
  can call any other. `--access-policy enforce` limits each module to its declared
  `metadata.json` dependencies. It is off by default because `ui_qml` callers are not
  yet in the derived allow-list (Basecamp README, "Inter-module access enforcement").
- Any module can `configure` itself into a role on the signer manager, the keystore and the Monero
  backend. The Bitcoin and Zcash backends refuse that unless the caller is already custodian.
- **EVM and Bitcoin signing layer:**
  - Any module can name itself the keystore's manager and then sign inside an account unlock with no
    password, bypassing the signer manager's `apps` and `confirm` checks.
  - A custodian can grant an unlock with `confirm: false`; requests it covers are signed without
    being shown, announced only by `signed_without_asking` and listed by `unattended_signatures()`.
    The shipped GUIs never grant one (per evm-wallet.md; bitcoin-wallet.md leaves the keys app open);
    `evm_keystore_cli` can. Every Bitcoin send's requester is the wallet core, so such an unlock for
    `bitcoin_wallet_core_module` would cover sends any module asked for (inferred; whether one can be
    granted for a Bitcoin account is unverified).
  - An approver can approve covered requests with no password. Per the contract (not exercised), it
    can also consent to opening an *unlocked* Bitcoin wallet, which hands the requesting module,
    possibly itself, the wallet's descriptors.
  - `keycard_module.sign` (with a PIN) is not limited to the manager and its card-management methods
    are ungated. Its `administer` call, which includes a factory reset that needs no PIN, admits only
    `keycard_ui` or the host anchor.
  - Nothing services `keystore_module.request_approval` any more: a caller still using it waits
    for nothing. Use the manager's.
- **Bitcoin:** several core job kinds are open to any module (from reading the code, not exercised): `open_wallet` (which closes the open
  wallet first), `close_wallet`, `build_send` / `bump_fee` (which lock coins persistently; cancelling
  is backend-only) and `rebroadcast`. `bitcoind_module` checks no caller: anyone can change its
  settings (including the proxy and private broadcast), start or stop it, or use its allowlisted
  `rpc()`, which includes `sendrawtransaction`.
- **Zcash:** nothing ungated spends, exports a secret or repoints servers; the core answers only
  the backend. But any module can read balances, history with memos and every send's preview, and
  `zebrad_module` checks no caller: anyone can stop or start the node, open an unauthenticated
  lightwalletd port, or relay `sendrawtransaction`.
- **Monero** (all still true in 0.2.0): while a wallet is open, the core's
  `startJob("create_transaction")` / `startJob("commit_transaction", {txHandle})` take no password
  and no approval; the only new refusal, `waiting_for_tor`, is a privacy guard, not an
  authorization. `txHandle`s are sequential (`tx1`, `tx2`, …). Any named module can `cancel_send`.
  `monero_node_module.get_node_config` (and `effective_node`) return the daemon RPC password
  unredacted, and `set_node_config` bypasses the backend's custodian gate except while a wallet is
  open on that network; it can now also point "Tor" traffic at another SOCKS proxy or force a direct
  route. The new Tor settings (`set_tor_use`, `set_local_sends`) are custodian-only, but
  `monerod_module` is ungated, so any module can turn off its `txProxy`.
- **EVM:** `eth_rpc_module`, `beacon_api_module` and `verified_proxy_module` have no caller gating:
  a module can repoint endpoints, turn off verified-proxy mode, and broadcast raw transactions, and
  `getConfigUnredacted` returns execution URLs with their credentials.
- **Tor:** the Bitcoin, Monero and Zcash wallets default "Use Tor for" to `identifying`: sends go
  over Tor, but Bitcoin's Kyoto headers and filters, Monero's catch-up sync and Zcash's block
  downloads go over clearnet unless the person changes it. `tor_module`'s loopback SOCKS port (on by
  default) has no authentication, so any local program can use it; its HTTP-over-IPC requests are
  isolated per calling module. See [platform.md](platform.md).
- The `*_cli` relays (`evm_keystore_cli`, `evm_signer_cli`, `bitcoin_wallet_cli`,
  `monero_wallet_cli`, `zcash_wallet_cli`) don't check their own callers. Once an operator enrols
  one in a role, anyone can drive it.

If Muster becomes the place people approve multi-party transactions, design for this:
assume a co-resident module can see and cancel requests, and never let a status reply
stand in for the user's own confirmation.

## Recipes for a third-party module (Muster)

- **EVM transaction:** `tx_sender_module.prepare` → `send` gives `{requestId, handle}`.
  `muster_ui` raises `evm.signing.approve {handle}`, then you poll
  `send_status(requestId)` until `final`. **The poll is what broadcasts.** Never sign
  `tx` legs yourself; that bypasses the device's only nonce ledger.
- **EVM message / EIP-712 / digest:** `signer_manager_module.request_approval(intent)` gives
  `{handle, receipt}`. Raise `evm.signing.approve {handle}`, then
  `approval_status` → `fetch_result` → `ack_result` (or `cancel_approval` to give up). The receipt
  is returned **once**, so keep it in memory and never log it. Intent shape and limits:
  [evm-wallet.md](evm-wallet.md).
- **Bitcoin payment:** the person must already have a wallet open in the Bitcoin wallet app.
  `bitcoin_wallet_backend.request_send(...)` gives `{requestId}`; poll `send_status` until it is
  `awaiting_approval` with an `approvalHandle`, have `muster_ui` raise
  `evm.signing.approve {handle: approvalHandle}`, then poll until `sent`, `failed`, `cancelled` or
  `unknown` (treat `unknown` as possibly broadcast). `cancel_send` as soon as you give up: there is
  one send slot per wallet.
- **Bitcoin receive:** `receive_address()` per request, checking `fresh`; history rows carry no
  address, so match through the core's ungated `utxos()` (confirmed coins only).
- **Monero payment:** either Muster becomes approver (`configure`, or ship a
  `roles.json`) and draws its own review screen, or a human uses `monero_wallet_cli`.
  To keep Muster away from the password, have `muster_ui` raise
  `monero.wallet.unlock {wallet}` so the user unlocks in `monero_wallet_ui`.
- **Monero receive:** `create_subaddress` per request, then poll `history()` and match
  on `account` + `subaddrIndex`.
- **Zcash payment:** have `muster_ui` raise `zcash.wallet.unlock {wallet}`, then call
  `zcash_wallet_backend.prepare_send` and poll `send_status`. A running `zcash_wallet_ui` with the
  wallet open and no send of its own on screen shows the send as "Requested by <your module>" and the
  user approves with the password, so Muster never sees it. If the GUI isn't running, the preview
  expires after 120 s. Becoming approver instead needs the custodian to `configure` you, and the password then passes
  through your UI.
- **Zcash receive:** `receive_info()` is open to anyone, but a fresh address needs a role, and
  history rows don't name the address: ask the payer for a memo (a ZIP 321 URI) or a unique amount.
- **Before any of this:** check `caller_identity()` from the Nim module. Whether
  `lp_client_create(…)` from Nim yields `Module{muster_module}` is **unverified**. Then
  check [guides/compatibility.md](../guides/compatibility.md) for the SDK generation
  Muster must be built against to load next to these modules.
