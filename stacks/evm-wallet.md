# EVM wallet & signers stack

**Pinned at:** Basecamp 0.3.2 (`f2fae63`); beacon_api_module 0.2.0 (`d0ac27d`), eth_rpc_module 0.2.0 (`9590ff3`), eth_rpc_ui 0.2.0 (`37338ab`), eth_wallet_backend 0.2.0 (`23b6423`), eth_wallet_ui 0.2.0 (`6a43607`), evm_assets_module 0.2.0 (`8d6a71c`), evm_keystore_cli 0.2.0 (`c6db2ad`), evm_keystore_ui 0.2.0 (`f192df8`), evm_signer_cli 0.2.1 (`2cb46d8`), evm_signer_ui 0.2.1 (`4b4b196`), fee_module 0.2.0 (`f2065e7`), keycard_module 0.2.0 (`b7d385c`), keycard_shell_module 0.2.0 (`a6db30e`), keycard_ui 0.2.0 (`4ab5170`), keystore_module 0.2.1 (`de0b8a1`), signer_manager_module 0.2.1 (`152c96d`), token_list_module 0.2.0 (`5750f54`), token_list_ui 0.2.0 (`33d9563`), tx_sender_module 0.2.0 (`f1754c3`), uniswap_backend 0.2.0 (`d1cc6d1`), uniswap_module 0.2.0 (`2755021`), uniswap_ui 0.2.0 (`65f2518`), verified_proxy_module 0.2.1 (`3c4dd15`), verified_proxy_ui 0.2.0 (`552125d`).

The Ethereum/EVM wallet that Logos Basecamp 0.3.2 offers through its default catalog
(`logos-co/logos-modules-release`), and the **signing layer** that the EVM wallet and the
[Bitcoin wallet](bitcoin-wallet.md) share. None of these modules ships inside the app; all 24
come from the catalog, released 2026-11-28. They are at `0.2.0`, except `keystore_module`,
`signer_manager_module`, `evm_signer_ui`, `evm_signer_cli` and `verified_proxy_module` at `0.2.1`.
Five packages are new since the `0.1.x` line: `signer_manager_module`, `keycard_module`,
`keycard_shell_module`, `keycard_ui` and `beacon_api_module`. Every claim below was read at the
source commit on each module's card (`registry.json` → `source.commit`), not at HEAD. Links go to
the source at that commit; the reference list is at the bottom. **unverified** marks anything not
confirmed in code.

## 1. Design in one paragraph

Since `0.2.x`, signing is split in two. **`signer_manager_module` holds no keys.** Any named
module asks it for a signature (`request_approval`). The configured **approver** (`evm_signer_ui`,
or `evm_signer_cli` headless) shows a person the manager's own lines and passes on whatever the
account's signer needs: a password, a PIN, or nothing. The manager computes every digest itself,
hands it to the account's **signer**, and checks each signature against the account before the
requester can collect it with its one-time receipt. Signers implement `logos.signer/1`:
`keystore_module` for software keys in scrypt files, `keycard_module` for a Keycard in a smart-card
reader, and `keycard_shell_module` for a Keycard Shell over USB. A **wallet** (one seed, whichever
signers hold it) is unlocked once per session in the Signer app; until then no signer lists its
accounts and every module's data about it stays sealed. The keystore is still the only module that
holds software keys, and it has no network code. It now signs hashes for the manager alone (its
Tier M) and has no approval queue that any shipped surface services. Account mutation stays with the
keystore's **custodian** (`evm_keystore_ui` / `evm_keystore_cli`); Keycard accounts are added in
`keycard_ui`. `tx_sender_module` is still the device's one sender: it owns the nonce ledger, turns
a bundle of calls into **one** approval through the manager, broadcasts through `eth_rpc_module`,
and keeps a sealed write-ahead history. All RPC goes through `eth_rpc_module`, a per-chain,
fail-closed, SOCKS-capable client with optional light-client verification by
`verified_proxy_module`, which now takes its consensus-layer providers from `beacon_api_module`.
[sm-readme] [sm-moves] [ks-readme-signer] [tx-readme]

## 2. Modules

| module | type | role | holds key material? | depends on (catalog manifest) |
|---|---|---|---|---|
| [signer_manager_module](../modules/signer_manager_module/README.md) | core (Rust, `multi`) | **Keyless coordinator**: approval queue, render and commitment, digests, signature checks; wallet unlock ("ways in"); account unlock terms; Bitcoin wallet opens | No signing keys. A password or PIN passes through it for one call; it holds unlocked wallets' seed keys (data-encryption keys) in memory | keystore_module; opt. keycard_module, keycard_shell_module |
| [keystore_module](../modules/keystore_module/README.md) | core (Rust) | **Signer** for software keys: scrypt vaults, BIP-39/32 HD (EVM, plus BIP84/BIP86 Bitcoin), signs the manager's hashes | **Yes**, the only module with software keys | — (binds `logos.wallets/1` to the manager at runtime) |
| [keycard_module](../modules/keycard_module/README.md) | core (Rust) | **Signer**: a Keycard in a PC/SC reader. Signs hashes once its PIN opens the card | Keys stay on the card. Keeps a 3.x card's pairing | — |
| [keycard_shell_module](../modules/keycard_shell_module/README.md) | core (Rust) | **Signer**: a Keycard Shell over USB. Shows each whole request on its own screen and signs when its person confirms there | No | — |
| [keycard_ui](../modules/keycard_ui/README.md) | ui_qml | Keycard app: adds, renames and removes card and Shell accounts; card administration. Provides `evm.accounts.manage` (handoff) | Passes PINs, PUKs and phrases through | keycard_module, keycard_shell_module, signer_manager_module |
| [evm_signer_ui](../modules/evm_signer_ui/README.md) | ui_qml | **Approver** ("Signer" app): shows the manager's lines, takes the password or PIN; Wallets and Passwords tabs unlock wallets. Provides `evm.signing.approve` and `wallets.unlock` | Password or PIN, for one call | signer_manager_module; opt. token_list_module |
| [evm_signer_cli](../modules/evm_signer_cli/README.md) | core | Headless approver over `logosctl watch` / `logosctl call`, including wallet unlock | Password, PIN or wallet secret, per call | signer_manager_module; opt. token_list_module |
| [evm_keystore_ui](../modules/evm_keystore_ui/README.md) | ui_qml | **Custodian** ("Keystore" app): create, import, export, delete, rename; decides apps' wallet opens. Provides `evm.accounts.manage` (handoff) and `keystore.accounts.open` | Passes phrases, keys and passwords through | keystore_module, signer_manager_module |
| [evm_keystore_cli](../modules/evm_keystore_cli/README.md) | core | Headless custodian: relays the keystore's Tier D and the manager's custodian methods under its own name | Passes them through | keystore_module, signer_manager_module |
| [tx_sender_module](../modules/tx_sender_module/README.md) | core (`multi`) | The one sender: nonce ledger, bundle approval through the manager, ordered broadcast, sealed history | No | eth_rpc_module, fee_module, signer_manager_module |
| [fee_module](../modules/fee_module/README.md) | core | EIP-1559 slow/normal/fast tiers from `eth_feeHistory`; bundle gas estimation with ERC-20 approve overrides | No | eth_rpc_module |
| [eth_rpc_module](../modules/eth_rpc_module/README.md) | core | Device-wide chain registry plus fail-closed JSON-RPC keyed by `chainId`; socks5h/Tor | No | — ; opt. modules_state, verified_proxy_module |
| [eth_rpc_ui](../modules/eth_rpc_ui/README.md) | ui_qml | Edits enabled networks and scope, chain metadata, endpoints, verified mode and each chain's beacon providers. Provides `evm.rpc.configure` | No | eth_rpc_module, beacon_api_module |
| [beacon_api_module](../modules/beacon_api_module/README.md) | core (Rust) | Consensus-layer (Beacon API) provider lists per chain, with failover and fail-closed socks5h proxying; the verified proxy's beacon URLs | No | — |
| [verified_proxy_module](../modules/verified_proxy_module/README.md) | core (C++) | Nimbus `libverifproxy` light client: proof-checked `eth_*` | No | beacon_api_module |
| [verified_proxy_ui](../modules/verified_proxy_ui/README.md) | ui_qml | Configures and operates the proxy. Provides `evm.verified_routing.operate` | No | verified_proxy_module, beacon_api_module |
| [token_list_module](../modules/token_list_module/README.md) | core | Token catalogue (embedded Uniswap list, URLs, custom) plus the per-device enabled set | No | — |
| [token_list_ui](../modules/token_list_ui/README.md) | ui_qml | Token catalogue UI. Provides `evm.token_lists.configure` | No | token_list_module |
| [evm_assets_module](../modules/evm_assets_module/README.md) | core | Native/ERC-20 rows, Multicall3 balances, unsigned transfer building, history decoration | No | eth_rpc_module |
| [uniswap_module](../modules/uniswap_module/README.md) | core | V2/V3/V4 prices and quotes; builds `[approve?, swap]` calls | No | eth_rpc_module |
| [uniswap_backend](../modules/uniswap_backend/README.md) | core | Swap app composer (quote, swap, swap history) | No | eth_rpc, token_list, evm_assets, fee, keystore (name reads), signer_manager (roster, wallets), tx_sender, uniswap_module |
| [uniswap_ui](../modules/uniswap_ui/README.md) | ui_qml | Swap view | No | uniswap_backend |
| [eth_wallet_backend](../modules/eth_wallet_backend/README.md) | core | Wallet composer: networks, tokens, multi-chain balances, sends, sealed contacts | No | eth_rpc, fee, keystore (label and provenance reads), token_list, evm_assets, tx_sender, signer_manager (inventory) |
| [eth_wallet_ui](../modules/eth_wallet_ui/README.md) | ui_qml | Wallet view. **Provides `evm.transactions.send`** for other apps | No | eth_wallet_backend, tx_sender_module |

Related code outside the catalog: **logos-signer-interface** defines `logos.signer/1`
(`signer.lidl`, what every signer implements) and `logos.wallets/1` (`wallets.lidl`, what the
manager offers holders and data owners); the manager's `Cargo.toml` pins it at `d8cfff8`.
**logos-evm-net-proxy** is the fail-closed `reqwest` client constructor, vendored as
`src/proxy.rs` in `eth_rpc_module`, `token_list_module` and `beacon_api_module` (whose copy calls
it `logos-net-proxy`) [rpc-readme] [ba-readme]. **logos-tx-decoder** is an offline calldata/ABI decoder that produces the signer's
"interpretation" lines; `evm_signer_ui` links it as an external library and `evm_signer_cli` pins
it in `Cargo.toml` (rev `b051b3a`). **logos-account-kit** is the shared `WalletCard` and account
picker, vendored into the Signer, Keystore, Keycard, wallet and Uniswap apps (`qml/accountkit`).
**logos-evm-tx-kit** holds the QML fee picker and review dialog, vendored into
`eth_wallet_ui/src/qml/kit`. A QR signer (`qr_signer_module`) is referenced in code but is **not
released**, and the manager does not consult it by default [sm-tiers].

## 3. Dependency and call graph

Solid arrows are module calls (caller → callee). Dotted arrows are optional dependencies or
calls a module makes back to the manager. Thick labelled arrows are Basecamp app-to-app intents
(QML `logos.request`).

```mermaid
flowchart LR
  subgraph apps[Apps]
    WUI[eth_wallet_ui]; UUI[uniswap_ui]; WB[eth_wallet_backend]; UB[uniswap_backend]
  end
  subgraph surfaces[Human surfaces]
    SUI[evm_signer_ui<br/>approver]; SCLI[evm_signer_cli<br/>approver]
    KUI[evm_keystore_ui<br/>custodian]; KCLI[evm_keystore_cli<br/>custodian]; KCUI[keycard_ui]
    RUI[eth_rpc_ui]; TUI[token_list_ui]; VUI[verified_proxy_ui]
  end
  subgraph signing[Signing layer]
    SM[signer_manager_module<br/>no keys]; KS[(keystore_module)]; KC[(keycard_module)]; KSH[(keycard_shell_module)]
  end
  subgraph core[Reusable core]
    TX[tx_sender_module]; FEE[fee_module]; AS[evm_assets_module]; UNI[uniswap_module]
    TL[token_list_module]; RPC[eth_rpc_module]; VP[verified_proxy_module]; BA[beacon_api_module]
  end
  X[third-party module]:::ext
  BTC[bitcoin_wallet_core_module]:::ext
  WUI --> WB & TX
  UUI --> UB
  WB --> RPC & FEE & TL & AS & TX
  WB -- "accounts, roster, wallets, data_key" --> SM
  WB -- "provenance reads" --> KS
  UB --> RPC & FEE & TL & AS & TX & UNI
  UB -- "roster, wallets" --> SM
  UB -- "name reads" --> KS
  TX --> RPC & FEE
  TX -- "Tier B: request_approval" --> SM
  SM -- "Tier M: sign, unlock" --> KS
  SM -- "sign, unlock_key" --> KC & KSH
  KS & KC & KSH -. "enroll_seed, data_key" .-> SM
  FEE & AS & UNI --> RPC
  RPC -.-> VP
  VP -- "beacon URLs at start()" --> BA
  SUI & SCLI -- "Tier A: acknowledge/approve, unlock_wallet" --> SM
  SUI & SCLI -.-> TL
  KUI & KCLI -- "Tier D: mutate" --> KS
  KUI & KCLI -- "custodian: opens" --> SM
  KCUI --> KC & KSH
  RUI --> RPC & BA
  TUI --> TL
  VUI --> VP & BA
  X -- "accounts + Tier B" --> SM
  X -- "prepare/send/send_status" --> TX
  BTC -- "Tier B, see bitcoin-wallet.md" --> SM
  WUI == "evm.signing.approve {handle}" ==> SUI
  UUI == "evm.signing.approve {handle}" ==> SUI
  WUI == "wallets.unlock" ==> SUI
  KCUI == "wallets.unlock" ==> SUI
  WUI == "evm.accounts.manage" ==> KUI
  classDef ext stroke-dasharray: 5 5
```

`evm.accounts.manage` has two providers, `evm_keystore_ui` and `keycard_ui`; when both are
installed, Basecamp's chooser lists them and the user picks [bc-intents-overview].

## 4. The signing layer

### 4.1 Who does what

| Party | Module(s) | What it may do |
|---|---|---|
| **Requester** | any plainly named module (`tx_sender_module`, `bitcoin_wallet_core_module`, yours) | ask (`request_approval`), poll, collect with its receipt, cancel |
| **Approver** | `evm_signer_ui` by default; `evm_signer_cli` once configured | see the queue, claim one request for display, choose its signer, approve or reject; unlock and lock wallets, set their rules and passwords |
| **Custodian** | `evm_keystore_ui` by default; `evm_keystore_cli` once configured | decide apps' wallet-open and unlock requests; unlock or lock accounts for signing; and, on the keystore, create, import, export and delete keys (the keystore's own custodian role) |
| **Signer** | `keystore_module`, `keycard_shell_module`, `keycard_module` by default | list accounts while their wallet is unlocked; sign what the manager hands it; give a seed's unlock key |
| **Manager** | `signer_manager_module` (the keystore's default `managers` entry) | the only module the keystore signs for (Tier M) |

[sm-tiers] [ks-specs-signer]

### 4.2 How a request moves

1. A named module calls `signer_manager_module.request_approval(intent_json)` and gets
   `{ ok, handle: "smh_…", receipt: "smc_…", state }` at once. The intent is the keystore's
   old shape, unchanged: `{ address | group, purpose?, legs }` with legs `tx`, `message`,
   `digest`, `typed_data` (EVM) or exactly one `psbt` (Bitcoin). The manager parses it once and
   finds every signer holding the account. **A request no holder can take is refused here,
   before anything is shown** [sm-intent] [sm-refuse].
2. The approver polls `pending()` and claims the head of the queue with `acknowledge(handle)` →
   `{ ok, handle, bundle_id, requester, claim_lines, render_lines, signer, collects, account,
   unlocked, signers, explicit }`. `collects` is `password`, `pin` or `nothing`; `unlocked` says
   an unlock covers the request; `signers` lists every holder with `canTake` and, when it can't,
   `why`. `choose_signer` picks another holder, and `approval_signers` re-reads them after a
   signer's accounts change [sm-api] [sm-holders].
3. The person approves: `approve(handle, bundle_id, password)` with the password or PIN, or an
   empty string when the signer collects nothing or an unlock covers the request. The manager
   re-derives the commitment, checks the echoed `bundle_id`, computes one digest per item
   (EIP-155 or EIP-1559 transaction hash, EIP-191 or EIP-712 digest, or the opaque digest) and
   calls the signer's `sign`, passing the secret only when one was typed. It answers
   `{ ok, signed_count }`, or `{ ok, state: "signing" }` while a device waits for its person.
4. Each EVM signature must recover to the account before the manager builds the result itself:
   the signed EIP-2718 envelope for a `tx` leg, or a 65-byte signature for the others. A failed
   check, `wrong_secret`, `locked`, `unavailable` or `signer_changed` leaves the request on screen
   [sm-moves] [sm-api].
5. The requester collects `{ ok, signed: [...] }` with `fetch_result(handle, receipt)`, then
   `ack_result`.

The approver gets a **count**, never the signatures. The requester never sees the password or the
render lines. A device that refuses on its own screen settles the request `rejected`.

### 4.3 One account, several signers

The same account may be held by the keystore, a Keycard in a reader, a Shell over USB, and later a
QR wallet. The manager groups them by what the account is (an EVM account by its lowercase
address) and ranks the holders: the keystore first, then connected devices (a reader before a USB
Shell), then QR wallets, then devices that aren't connected; within each, the configured `signers`
order. A request goes to the first holder that is ready and can take it, unless the person chooses
another. A signer that **shows requests on its own screen** (the Shell) takes them whole, one per
request (`evm_transaction`, `evm_message`, `evm_typed_data`, `btc_psbt`), so it cannot take a bare
`digest` or a request of several legs. If no holder can take a request, it is refused at
`request_approval`. A two-call bundle (approve + swap) from an account that only a Shell holds is
therefore refused. `roster()` lists every account once with all its holders; `accounts()` lists
each under one holder [sm-holders] [sm-signers].

### 4.4 Wallets: seeds, ways in, data keys

A **wallet** is a seed, whichever signers hold it. Each module keeps its own data about a wallet
(the keystore's index, Keycard account lists, `tx_sender` history, wallet contacts) sealed under
keys the manager derives for that module, and the person unlocks the wallet **once per session in
the Signer app, for every module at once** [sm-wallets] [su-specs-wallets]:

- **The unlock key** is the compressed public key at `m/1280263247'/n'` of the seed, which every
  holder gives (`unlock_key` in the signer interface). Nothing signs under that purpose.
- **Ways in.** A wallet's rule is one or more ways in, each a set of factors that must all be
  present: `device` (the unlock key, from any holder: the card's PIN, a press on the Shell, or the
  keystore wallet's own password) and named passwords (`password:<id>`). "Device only" is the
  default. A rule `[[]]` means **always unlocked**, which the spec says is as readable as storing
  the data in the clear. Named passwords are scrypt-derived (N = 2^17) and can be shared by
  several wallets.
- **Unlocking**: the approver calls `unlock_wallet({ seed, way, holder?, secret?, passwords? })`;
  a device step answers `{ state: "device", handle }` and is followed with `unlock_progress`.
  Apps raise the intent `wallets.unlock { seeds?, signer?, openHandle? }`, which `evm_signer_ui`
  provides.
- **Data keys**: `data_key({ seed, scope, generation? })` returns the *caller's own* HKDF-derived
  key for that wallet's data, or `code: "locked"`. `"profile"` instead of a seed opens while any
  wallet is unlocked (used for contacts and settings).
- **While a wallet is locked**: no signer lists its accounts (so `request_approval` for them is
  refused), `keystore_module.list_accounts` and the other keystore reads leave it out (counted as
  `lockedWallets` in `list_groups`), `tx_sender_module.send` / `history` answer
  `code: "locked"`, and an approved send's `send_status` is held with `locked: true`
  [ks-specs-sealed] [tx-locked].
- **Restart** locks everything except always-unlocked wallets. `lock_wallets({})` locks every
  wallet a lock can close; an always-unlocked one stays open.
- **Events**: `wallets_changed(seed)` and `wallets_locked(count)`; re-read `wallets()` and ask
  `data_key` again.

Files: `<manager instance>/unlock/seeds.json` and `passwords.json`, directory 0700 and files 0600,
holding no key in the clear [sm-wallets].

### 4.5 Unlocking an account for signing (TTL, count, apps)

Separate from the wallet unlock above, an account **in the keystore** can stay unlocked for
signing on terms a person set [sm-open] [sm-terms] [ks-specs-unlock]:

- **Who grants it.** The custodian: `signer_manager_module.unlock({ account, password, ttlMs?,
  count?, apps, confirm? })`, or `approve_access` with `unlock` terms when an app asked with
  `request_unlock({ account, ttlMs?, count?, apps?, confirm?, reason? })`. In the shipped GUIs
  **nobody grants it**: `evm_signer_ui` "never unlocks an account for signing", and
  `evm_keystore_ui` removed its unlock sheet, so an app's unlock request "can only be rejected"
  [su-specs-nopw] [kui-readme]. Headless, `evm_keystore_cli unlock @file` relays it.
- **Terms.** The keystore holds the key in memory, locked into RAM where the OS allows it, and
  enforces `ttlMs` and `count`. **With neither, the unlock lasts until it is locked or the module restarts.**
  The manager enforces `apps` (empty means the module that asked; `"*"` any module, allowed only
  with confirmation) and `confirm` (default `true`). Terms of `count: 0` or `ttlMs: 0` are refused.
- **`confirm: true`**: a covered request still goes through the approver, who approves with no
  password.
- **`confirm: false`** (named apps only): a covered request is **signed as it arrives, unseen**,
  and settles at once. The manager emits `signed_without_asking(handle)` and lists it in
  `unattended_signatures()` (approver and custodian only).
- Only the keystore's copy of an account can be unlocked; device accounts sign on their own
  terms, and `request_unlock` for one is refused. The manager locks every account when it starts,
  and checks the keystore still holds an unlock before treating a request as covered.

### 4.6 Keycard signers

- **`keycard_module`** (PC/SC reader) is a hash signer with no screen: `signer_info` says
  `requestKinds: ["hash"]`, `showsRequest: false`, `collects: "pin"`. The person reads the
  manager's lines in the Signer app and types the card's PIN there; the PIN reaches the card
  through the manager and this module over the card's secure channel, and none of them keeps it.
  EVM accounts are `m/44'/60'/0'/0/i`; native segwit and taproot (taproot needs applet 4.0) too.
  A 4.0 card whose identity Keycard's CA didn't sign is refused unless the person trusts that card
  (`trust_card`) after a counterfeit warning. The applet's alternate PIN opens a decoy wallet with
  different keys, which signs nothing for the account [kcm-readme] [kcm-specs-signing].
- **`keycard_shell_module`** (Keycard Shell over USB) shows each whole request on the Shell's
  screen, collects nothing, and signs when its person confirms there. One request at a time;
  a second is `busy`. On Linux the HID device needs the repo's udev rule [kcs-readme]
  [kcs-signing].
- **Both** keep only public account material, sealed per seed under their `data_key`, so a
  locked wallet's card accounts are not offered. Both register a card's seed with the manager
  (`enroll_seed`) when accounts are added. `keycard_ui` is the app for adding accounts and card
  administration; it raises `wallets.unlock` for a locked wallet [kcm-specs-accounts] [kcu-readme].
- Every signature a device returns is checked by the manager against the account and the
  request before release.

## 5. Trust boundaries and roles

**Key custody.** Software keys exist only as scrypt vaults in `keystore_module`'s instance
directory (`keystore/v2/`, files named at random). A key is decrypted for one `sign` call with the
password the person typed (or inside the custodian methods that prove a password), or held in
memory inside a custodian-granted unlock, and wiped afterwards. Nothing returns a private key.
Values that leave the keystore are addresses, signatures and seeds' public unlock keys (to the
manager), re-encrypted keystore JSON, a Bitcoin account's xpub, descriptors and database key (to
the manager or custodian only), the phrase from `create_mnemonic` (once), and a kept phrase from
`show_phrase` (custodian, with its password). Keycard keys never leave the card. The manager sees
the **password or PIN in transit** for each approval, and holds each unlocked wallet's seed key
(for data, not signing) in memory; neither is written to disk in the clear [ks-specs-memory]
[ks-specs-signer] [sm-wallets].

**Roles on the signer manager.** `configure({ "approvers": …, "custodians": …, "signers": … })`
takes a name or a list for each. Defaults: approver `evm_signer_ui`, custodian `evm_keystore_ui`,
signers `keystore_module`, `keycard_shell_module`, `keycard_module` [sm-gate]. The call is
**total**: a role or list the document doesn't name is held by nobody, and a malformed document or
an unknown key (such as the singular `approver`) changes nothing. Roles live **in memory only**:
`on_context_ready` loads only the `unlock/` files, so every manager restart reverts to the
defaults [sm-core]. `caller_identity()` reports `{ ok, kind, identity, approvers, custodians,
signers }`, everything a total `configure` must repeat.

| Tier | Methods | Admits |
|---|---|---|
| A | `pending`, `acknowledge`, `choose_signer`, `approval_signers`, `approve`, `reject`; `wallet_settings`, `unlock_wallet`, `unlock_progress`, `cancel_unlock`, `lock_wallets`, `set_rule`, `change_keys`, `set_names`, `create_password`, `rename_password`, `change_password`, `remove_password` | a configured approver |
| B | `request_approval`, `approval_status`, `fetch_result`, `ack_result`, `cancel_approval` (all but the first also need the receipt); `roster`; `request_open`, `request_unlock`; `wallets`, `data_key` (own keys only) | any plainly named module |
| C (ungated) | `accounts`, `signers`, `caller_identity`, **`configure`** | anyone |
| A and D | `access_requests`, `acknowledge_access`, `approve_access`, `reject_access` (an approver decides opens only); `unlocked`, `unattended_signatures` | approver or custodian |
| D | `open_accounts`, `unlock`, `lock` | a configured custodian |
| signer | `enroll_seed`, `name_seed`, `forget_seed` (the last two for a seed it holds) | a configured signer module |
| open | `account_descriptors`, `close_account` for one's own wallet | the module a wallet is open for |

Refusals are the identical `{"ok":false,"error":"not authorized"}` [sm-tiers].

**Roles on the keystore.** `keystore_module.configure({ "approvers": …, "custodians": …,
"managers": … })` is total too; defaults `evm_signer_ui` / `evm_keystore_ui` /
`signer_manager_module`; in memory only [ks-specs-configure] [ks-gate].

| Tier | Methods | Admits |
|---|---|---|
| A | `pending`, `acknowledge`, `approve`, `reject` (the keystore's own queue, which no shipped surface services any more) | a configured approver |
| B | `request_approval`, `approval_status`, `fetch_result`, `ack_result`, `cancel_approval` | any plainly named module |
| C (ungated) | `list_accounts`, `has_address`, `get_labels`, `get_group_labels`, `list_groups`, `list_derivation_keys`, `get_provenance`, `get_account_wallets`, `caller_identity`, `list_phrases`, `older_keystore`, `signer_info`, **`configure`** | anyone |
| D | the `gate::TIER_D_METHODS` registry: create, import, export, derive, preview, label, delete, `remove_wallet`, `settle`, `remove_unexplained`, kept phrases, device wallets… | a configured custodian |
| M | `sign`, `sign_status`, `sign_result`, `cancel_sign`, `unlock`, `lock`, `database_key`, `device_database_key`, `unlock_key` and its job calls | a configured manager |
| M or D | `signer_accounts`, `unlocked`, `device_wallets`, `account_descriptors` | a manager or a custodian |

[ks-specs-tiers] [ks-specs-signer] [ks-gate-tiers]

**Keycard modules gate little.** `keycard_module` admits only the manager to `unlock_key*` and to
the `keycardAccount` routing field of `sign`, and only `keycard_ui` or the **host anchor** to
`administer` (which includes PIN-free `factory_reset`). Its other methods, `sign` with a PIN and
the account and card management calls (`add_accounts`, `remove_account`, `rename_*`,
`forget_saved_card`, `pair`, `change_pin`, `unblock_pin`, `trust_card`, `forget_card`), check no
caller at this commit [kcm-glue] [kcm-admin]. `keycard_shell_module` likewise checks the caller
only for `unlock_key*` and `keycardAccount` routing [kcs-glue].

**Caller attestation.** The manager and the keystore read `logos_rust_sdk::current_caller()`, a
token-bound name recorded by the host, never a name from an argument. `HostAnchor` (covering
`logosctl`, the shell, `core`, `capability_module` and relayed CLI tokens) is refused for every
role on purpose, so `logosctl call signer_manager_module approve …` and `logosctl call
keystore_module import_private_key …` always fail. `Derived`, `Operator` and `Unknown` callers are
refused too. Identity works only over the QtRO transport [ks-specs-identity].
`tx_sender_module` and `uniswap_backend` read the caller only to label it (`[asked by X]`,
`origin`, `meta.via`) and gate nothing on it [tx-readme].

**What a malicious co-resident module can do.** Basecamp 0.3.2 runs with *no* inter-module access
policy by default, so any loaded module can call any other [bc-main-policy].

1. **Take over the manager's roles.** `configure` is ungated, "deferred, not refuted"
   [sm-tiers]. Naming itself approver reveals every request through `acknowledge`, lets it
   `reject`, lock wallets, and **approve with an empty password any request a `confirm: true`
   unlock covers**. Without an unlock it still cannot sign: the password or PIN is the signer's
   check, a Shell asks its own person, and `approve` returns only `signed_count`. Per the contract
   (`approve_access`; not exercised, see [bitcoin-wallet.md](bitcoin-wallet.md)), an approver also
   consents to Bitcoin wallet opens without a password once the wallet is unlocked, which hands
   the requesting module (possibly itself) the wallet's descriptors. Naming itself custodian lets
   it decide opens and unlocks, though `unlock` still needs the account's password. Emptying
   `approvers` or `signers` denies all signing.
2. **Take over the keystore's roles.** The keystore's `configure` is just as ungated. A module
   that names itself **manager** reaches Tier M directly: `sign` needs the password, *except
   inside an unlock*, where it signs any hash for that account up to the unlock's count and time,
   bypassing the manager's `apps` and `confirm` checks (the spec names exactly this risk). Naming
   itself custodian gives it Tier D: create or import keys (`create_mnemonic` hands it the phrase),
   `forget_derivation` / `forget_phrase` / `forget_device_wallet` with no password, and
   password-checking methods as unmetered password oracles [ks-specs-security]. Dropping
   `signer_manager_module` from `managers` stops all keystore signing.
3. **Name itself a signer.** It can then refuse or stall requests and enrol seeds, but the
   manager checks every signature, so it cannot get a false one through [sm-tiers].
4. **Drive the headless relays.** `evm_keystore_cli` and `evm_signer_cli` do not gate their own
   callers. Once an operator names them in a role, any module or host can drive those roles
   through them [kc-readme] [sc-readme].
5. **Ask for anything.** Any named module may call `request_approval` (4 live per requester,
   16 total, 64 KiB) or `tx_sender_module.send` for any listed address. A human still decides.
   The signer shows the runtime-attested requester and marks the purpose "claimed by the
   requester".
6. **Retarget network config.** `eth_rpc_module`, `beacon_api_module` and `verified_proxy_module`
   have no caller gating. Any module can repoint a chain's endpoint, set `verifiedProxyMode` to
   `"off"`, broadcast raw transactions, swap beacon providers, or set a beacon proxy, which makes
   the verified proxy refuse to start for that chain [rpc-readme] [ba-readme] [vp-readme-beacon].
   `verified_proxy_module.getConfigUnredacted()` returns execution URLs with their credentials.
7. **Use a Keycard directly.** `keycard_module.sign` is not gated to the manager, so a module that
   has the PIN can have a card in a reader sign any hash without the Signer app. Its card
   management methods are also ungated (including `trust_card` for a card refused as
   uncertified, which must be in a reader).
8. **Impersonate from inside the shell.** All `ui_qml` plugins share Basecamp's process, so native
   code in the shell can take on `evm_signer_ui`'s identity. Tier A is a code-authority boundary,
   not a process boundary [ks-specs-identity] [su-specs-role].

## 6. Flows

All structured values cross IPC as JSON **strings**. Replies are `{ok:true,…}` or
`{ok:false,error}` (often with a `code`); bool methods fail soft to `false`. Numbers in
transactions are hex or decimal strings.

**6.1 Create or import a software account (custodian only: `evm_keystore_ui` / `evm_keystore_cli`)** [ks-specs-import]
1. `create_mnemonic(words: 12|15|18|21|24)` → `{ok, phrase}`. Nothing is persisted.
2. `import_mnemonic(params_json)` with `{phrase | keptPhrase+phrasePassword, password, passphrase?, accountIndex?, bip44Account?, change?, storage?: "plain"|"extkey", groupPassword?, groupLabel?, keepPhrase?: {password}}`
   → `{ok, address, path:"m/44'/60'/0'/0/0", group:"g_…", storage, index, origin:"derived", phrase}`
   (`phrase` is the kept phrase's id, or null), and emits `accounts_changed`.
   The path is `m/44'/60'/bip44Account'/change/accountIndex`; purpose and coin cannot change.
   `accountIndex` is the **address** index. The BIP-39 passphrase must be ASCII and is never kept.
   `keepPhrase` keeps the phrase in a vault of its own (off unless asked for).
3. After every import the keystore enrols the seed with the manager (`enroll_seed`) while the
   password is at hand, so the new wallet is unlocked at once [ks-specs-signer].
4. More accounts: `derive_next_account` / `derive_account_at` (an `extkey` group),
   `preview_addresses`, `preview_mnemonic`, or `import_seed_wallet` with `sourceGroup` (the phrase
   is checked against that wallet first). For a gap scan, ask `eth_rpc_module` which previewed
   addresses have history; the keystore has no network.
5. Other ways in: `import_private_key(hex, password)`, `import_keystore_json(json, pw, new_pw)`,
   `create_unrelated_account({password, acknowledgeUnrecoverable:true})` (no shipped screen
   reaches the last one). Out: `export_keystore_json(address, password)` → `{ok, keystore}`;
   `delete_account(address, password)` → bool; `remove_wallet({seed, password})` removes every
   file of a wallet and the Signer's record.
6. Keycard accounts are added in `keycard_ui` (`keycard_module.add_accounts` /
   `keycard_shell_module.add_accounts`), with the card's PIN or confirmed on the Shell.
   Bitcoin wallets: see [bitcoin-wallet.md](bitcoin-wallet.md).

**6.2 List accounts**
- **Every signer's accounts** (ungated): `signer_manager_module.accounts()` →
  `{ ok, accounts: [{ id, key, family, chain?, address?, label?, signer, available }] }`, each
  under one holder. Filter on `family == "evm"`. `roster()` (any named module) lists each account
  once with every holder and its `wallet` (master fingerprint, name). Both carry no xpub
  [sm-api] [sm-holders].
- **Only unlocked wallets' accounts appear.** `wallets()` (any named module) →
  `{ ok, wallets: [{ seed, name, named, locked, kinds, … }] }` tells you which are locked.
- `keystore_module.list_accounts()` still answers `{ok, accounts:[EIP-55], staged, unexplained,
  mismatched}` for software accounts of unlocked wallets only (when a manager is present). It
  settles the directory first, which can promote or sweep staged vaults [ks-readme-sealed].
  `get_labels`, `get_account_wallets` and `get_provenance` are unchanged in shape.
- `eth_wallet_backend.list_accounts()` relays the manager's EVM inventory; disconnected device
  accounts stay listed for reads [wb-readme].
- Events: `signer_manager_module` `accounts_changed(count)` (advisory; re-read) and
  `wallets_changed` / `wallets_locked`; `keystore_module` `accounts_changed(count)` (`-1` means
  unknown, not zero) [sm-events] [ks-specs-events].

**6.3 Balances** (all reads go through `eth_rpc_module`, and every reply carries a `route`:
`verified` | `proxied` | `direct`)
- Composite: `eth_wallet_backend.get_balances(address)` reads every enabled in-scope chain
  concurrently; each entry in `chains` carries its own `ok`, `chainId`, and balances and `route` or
  an error. Each chain gets a 15 s allowance [wb-readme].
- Direct: `eth_rpc_module.get_balance(chainId, address)` → `{ok, result:"0x…", route}`, or
  `evm_assets_module.get_balances(chain_id, address, tokens_json, token_sort)` with the rows from
  `token_list_module.list_offered(chainId)`.

**6.4 Send a transaction** [tx-contract] [tx-request-send] [tx-advance]
1. `tx_sender_module.prepare(json)` with `{chainId, from, calls:[{to, value?, data?, gasLimit?, gasLimitFallback?, label?, meta?}] (1..8), tier?: "slow"|"normal"|"fast", maxFeePerGas?, maxPriorityFeePerGas?, nonce?, deadlineMs?}`
   → `{ok, chainId, from, nonce, legs:[{to, value, data, gasLimit, gasSource, label}], maxFeePerGas, maxPriorityFeePerGas, gasLimit, feeCeilingWei(+…), maxCostWei(+…), assumptions, replaces?, feeSource, route, feeRoute, …}`.
   It reserves nothing, so it is safe on every keystroke. Its allowance is 120 s unless
   `deadlineMs` shrinks it.
2. `tx_sender_module.send(same + purpose ≤256 B)` → `{ok, pending:true, requestId, handle:"smh_…"}`.
   It **never** returns a hash. It reserves one nonce per call and calls
   `signer_manager_module.request_approval` with
   `{address: from, purpose: "<purpose> [asked by <caller>]", legs:[{kind:"tx", chain_id, tx:{to, value, nonce, gas_limit, data, fee_mode:"eip1559", max_fee_per_gas, max_priority_fee_per_gas}}]}`.
   The manager's requester is always `tx_sender_module`. A locked wallet answers `code: "locked"`.
3. Human step: the manager emits `approval_offered(handle)`. An open Signer polls `pending()`
   every 1 s, claims the head of the queue with `acknowledge`, and shows `claim_lines` and
   `render_lines` verbatim (full calldata, fee ceiling). Approve arms after a 500 ms dwell. The
   password (or PIN, or nothing) goes into `approve(handle, bundle_id, password)` →
   `{ok, signed_count}`, and the manager emits `approval_settled(handle,"approved")`
   [su-autoack] [su-specs-signs].
4. The requester polls `send_status(requestId)` about every 1.5 s **until `final: true`**. There
   is no background advancer: this poll *is* the broadcast. On the first poll after approval the
   sender calls `approval_status` → `fetch_result` (`{ok, signed:["0x<raw tx>",…]}`), then for
   each leg in order writes the history row, burns the nonce, calls
   `eth_rpc_module.send_raw_transaction` and records the hash, and finally calls `ack_result`.
   The first leg that doesn't land stops the rest. `status` is one of `awaitingApproval |
   broadcasting | stuck | broadcast | rejected | cancelled | failed`. `blocked: true` means the
   verified-proxy gate is holding the send; `locked: true` holds an approved send until its wallet
   is unlocked again.
   `{ok:false, final:false}` may still succeed later, so keep polling.
5. Afterwards: `history(address, chainId|0)`, `refresh_pending`, `refresh_tx_status`,
   `tx_details`. Events: `send_status_changed(requestId)`, `tx_status_changed(hash)`,
   `history_changed(address)`.

**6.5 Cancel or replace**
- `cancel_send(requestId)` works until the broadcast is claimed. It releases the nonces and calls
  the manager's `cancel_approval`. `live_sends()` lists sends that can still change.
- Replace: `prepare`/`send` a **single** call with `nonce` pinned. A suggested fee is raised past
  the pending one by at least 10% on both fields (`replaces` in the reply). A nonce already seen
  mined is refused. Nothing in the stack offers an on-chain "cancel"; replace with your own call
  [tx-contract].

**6.6 Message, typed-data and digest signing.** Ask `signer_manager_module.request_approval`
directly; no `tx_sender`, backend or UI wrapper exposes these legs [sm-intent] [ks-specs-request]:
- `{kind:"message", text}`: EIP-191 `personal_sign` over **displayable UTF-8 text only**, at most
  8 KiB; control characters other than tab, LF and CR, and bidi and zero-width characters, are
  refused [sm-displayable]. You cannot personal_sign arbitrary bytes.
- `{kind:"typed_data", typed_data:{types, primaryType, domain, message}}`: EIP-712. The manager
  computes the hash and renders every field; the message must carry exactly the declared fields.
- `{kind:"digest", digest:"0x<32 bytes>", purpose}`: raw ECDSA with no prefix, shown as opaque.
  A Shell cannot take one.
- Each result is a 65-byte `r‖s‖v` hex from alloy `Signature::as_bytes()`, which writes `v` as
  27 or 28 (alloy-primitives 1.7.3 in the manager's lockfile) [sm-sig].

**6.7 Token swap** [ub-readme]
`uniswap_backend.quote({chainId, from, tokenIn, tokenOut, amountUnits|amountIn, slippageBps?, deadlineMins?, tier?, recipient?,…})`
→ `swap(same)` → `{ok, pending, requestId, handle, purpose, amountOutMin, deadline}` →
`evm.signing.approve {handle}` → `swap_status(requestId)` until `final`. Underneath,
`uniswap_module.build_swap` returns `calls:[approve?, swap]` and `tx_sender_module.send` runs them
as one approval. `uniswap_module` seeds Ethereum, Sepolia, Optimism, Arbitrum and Base, but
`eth_rpc_module` seeds only chains 1, 11155111 and 560048; L2 swaps need an `eth_rpc_module` chain
config first. `uniswap_backend.accounts()` comes from the manager's roster, with
`signerWallets` for locked wallets.

## 7. Using this stack from a third-party module

This is the main section for a core module such as Muster's `muster_module` (Nim, calling over
`lp_*`) and its `muster_ui` (`ui_qml`).

| Need | Call | Gate |
|---|---|---|
| Enumerate accounts | `signer_manager_module.accounts()` (or `roster()`), filter `family == "evm"` | none (`roster`: named module) |
| Know which wallets are locked | `signer_manager_module.wallets()`; raise `wallets.unlock` from QML | named module |
| Get a tx signed **and broadcast** | `tx_sender_module.prepare` → `send` → human → `send_status` | none (human) |
| Get a message / EIP-712 / digest signed | `signer_manager_module.request_approval` → human → `approval_status` → `fetch_result` → `ack_result` | Tier B (named module) |
| Keep your own data per wallet | `signer_manager_module.data_key({seed, scope})` | named module; your own key only |
| Create or import accounts | **Not available to you.** Hand off with QML `logos.request("evm.accounts.manage")` | keystore Tier D |
| Read chain state | `eth_rpc_module.get_balance / call / get_transaction_count / raw_rpc` | none |

**(a) Enumerate addresses.** Read `accounts()` and keep the EVM rows; subscribe to the manager's
`accounts_changed`, `wallets_changed` and `wallets_locked` and re-read when they fire. An empty
list may only mean every wallet is locked: check `wallets()`, and have your QML raise
`logos.request("wallets.unlock", {}, cb)` (with no `seeds`, the Signer asks for each locked wallet
in turn). There is no xpub and no derivation API for non-custodians, so you cannot mint a fresh
address per session; ask the user to add accounts.

**(b) Get something signed (non-transaction).**
1. Pre-flight: call `signer_manager_module.caller_identity()` *from your module*. You need
   `{"kind":"module","identity":"muster_module","approvers":[…non-empty…],"signers":[…non-empty…]}`.
   Any other `kind` means every Tier B call answers `not authorized`. Whether
   `lp_client_create(…, origin)` from Nim yields `Module{muster_module}` is **unverified**.
2. `request_approval(intent_json)` with `{address, purpose, legs:[…]}` serialised to a string →
   `{ok, handle:"smh_…", receipt:"smc_…", state}`. It returns immediately. **The receipt is
   returned exactly once.** Keep it in memory and never log or emit it. The handle is public (it
   is broadcast on `approval_offered`). An address no unlocked wallet lists is refused here.
3. Get a human in front of it. See "Approval handshake" below.
4. Poll `approval_status(handle, receipt)` → `{ok, state:"offered"|"rendered"|"signing"|"settled", reason?:"approved"|"rejected"|"expired_no_ack"|"cancelled"}`.
   `approval_settled(handle, state)` fires for `approved`, `rejected` and a requester's
   `cancelled`, but **not** for `expired_no_ack`, so poll [sm-glue-settle].
   `approval_progress(handle, state)` fires for `rendered` and `signing`.
5. `fetch_result(handle, receipt)` → `{ok, signed:["0x…"]}`, one entry per leg in order. It can be
   repeated until `ack_result(handle, receipt)`. Call `cancel_approval` as soon as you give up; a
   device still working is told to stop.

**(c) Send a transaction.** Use `tx_sender_module` (§6.4) and do not sign `tx` legs yourself.
Building a `tx` leg, collecting the raw transaction with `fetch_result` and broadcasting it via
`eth_rpc_module.send_raw_transaction` bypasses the device's only nonce ledger; two senders reading
`latest` collide [tx-readme]. Pass a `purpose` (it becomes "<purpose> [asked by muster_module]")
and `meta` (stored and returned with the history row) so you can find your rows later.

**Approval handshake: who shows the request to a human.**
- **Basecamp, intent route (recommended).** Only QML can raise intents; core modules have no
  intent API [bc-intents-providers]. `muster_module` returns `handle` to `muster_ui`, which calls
  `logos.request("evm.signing.approve", { handle: handle }, cb)`. The shell confirms the dispatch
  with the user, then loads `evm_signer_ui`, which calls `acknowledge(handle)` [su-view-intent].
  Treat `cb` as **advisory** and settle from `send_status` / `approval_status`, as `eth_wallet_ui`
  does [wui-askapprove]: `ok` means approved. `cancelled` covers Reject, Back and displacement by a
  newer request; after Back or displacement the record is still approvable, and a rejection shows
  in your status poll. `bad_request` (handle unknown or settled), `not_declared` and `timeout` mean
  the path is closed, so call `cancel_send` / `cancel_approval`. `unavailable` means no signer is
  installed or access was denied; the user can still open the Signer by hand, so do **not**
  cancel. The shell's backstop is 10 min [bc-intents-calling].
- **Signer already open.** Its backend claims the head of the queue within about 1 s of
  `approval_offered`.
- **Nobody claims it.** The record expires after **60 s** (`expired_no_ack`) and nothing announces
  it. Once claimed, the human has no deadline. The Signer does not autoload [sm-limits]
  [su-specs-gaps].
- **Headless `logoscore`.** After each daemon start, an operator configures **both** modules, then
  loads the relays:
  ```bash
  logosctl call signer_manager_module configure '{"approvers":["evm_signer_ui","evm_signer_cli"],"custodians":["evm_keystore_ui","evm_keystore_cli"],"signers":["keystore_module","keycard_shell_module","keycard_module"]}'
  logosctl call keystore_module configure '{"approvers":["evm_signer_ui","evm_signer_cli"],"custodians":["evm_keystore_ui","evm_keystore_cli"],"managers":["signer_manager_module"]}'
  logosctl module load evm_signer_cli
  ```
  The keystore call is needed only for `evm_keystore_cli`. Unlock the wallet with
  `logosctl call evm_signer_cli unlock_wallet @unlock.json`, watch
  `logosctl watch evm_signer_cli --event prompt`, and answer with
  `logosctl call evm_signer_cli approve <handle> <bundle_id> @pwfile`, `confirm <handle>
  <bundle_id>` (no secret: a covering unlock or a device), or `reject <handle>`. Nothing approves
  unattended unless a custodian granted a `confirm: false` unlock; tests use an `approver_probe`
  fixture [sc-readme] [kc-readme].
- **No-code alternative for QML apps.** `logos.request("evm.transactions.send", {calls, purpose, chainId?, from?, tier?})`
  goes to `eth_wallet_ui`, which reviews, sends and polls itself. It answers once, at final: `ok`
  with `data:{status, hash, hashes}`, or the status word as the error. It answers `busy` if the
  wallet already has a send pending or has no account or network selected [wui-intent].

**Events to subscribe to:** `signer_manager_module`: `accounts_changed(count)`,
`approval_offered(handle)`, `approval_progress(handle, state)`, `approval_settled(handle, state)`,
`wallets_changed(seed)`, `wallets_locked(count)`, and `signed_without_asking(handle)` if you care
about unattended signing. `tx_sender_module`: `send_status_changed(requestId)`,
`tx_status_changed(hash)`, `history_changed(address)`. `send_status_changed` fires only when a
poll or cancel moves the state, so it does not replace polling. Do not make synchronous calls
from inside an event callback: the Signer measured 20 s timeouts from re-entering the IPC read
stack [su-events].

**Timeouts and limits**

| What | Value | Source |
|---|---|---|
| Unclaimed approval TTL / settled-record retention | 60 s / 120 s (results kept until `ack_result`) | [sm-limits] |
| Pending approvals | 4 per requester, 16 total; intent ≤ 64 KiB. **All sends share `tx_sender_module`'s 4** | [sm-limits] |
| Open / unlock requests | 2 per requester; 5 min unclaimed, then `expired_no_ack` | [sm-access] |
| Manager → signer calls | 20 s each (3 s for `signer_info`); a signer that doesn't answer rests 30 s | [sm-tiers] [sm-signers] |
| Keystore dispatch | single-threaded; `sign` runs scrypt inside the call | [ks-specs-concurrency] |
| `tx_sender` budgets | `prepare`, `send` and each `send_status`: 120 s (shrink with `deadlineMs`); `send` → manager 5 s; `stuck` after 180 s | [tx-budget] |
| Bundle | 1–8 calls; `label` ≤ 120 B, `meta` ≤ 4 KiB, `purpose` ≤ 256 B | [tx-contract] |
| Account unlock | `ttlMs` and `count` optional; neither means until locked or restart | [sm-terms] |
| Keycard Shell | one request at a time; powers off after 3 min without a press by default | [kcs-signing] |
| Basecamp intent backstop | 10 min, then `timeout` (the manager's record is still alive) | [bc-intents-calling] |

**`metadata.json`**
- `muster_module` (core): `"dependencies"` should include
  `{"name":"signer_manager_module","version":"~0.2.0"}` and
  `{"name":"tx_sender_module","version":"~0.2.0"}`. The manager pulls in `keystore_module`;
  `tx_sender_module` pulls in `eth_rpc_module` and `fee_module`. Add `eth_rpc_module` if you call
  it directly. Catalog modules use the `{name, version}` object form.
- `muster_ui` (ui_qml): `"uses": [{"intent":"evm.signing.approve"}, {"intent":"wallets.unlock"}]`,
  plus `{"intent":"evm.accounts.manage"}` and/or `{"intent":"evm.transactions.send"}` if used.
  Entries must be **objects**; a bare string array is silently ignored and every request fails
  `not_declared` [bc-intents-calling].
- Nothing depends on `evm_signer_ui`. Basecamp offers to install a provider when an intent finds
  none (catalog `provides`).

## 8. Configuration and persistence

- **Chains.** `eth_rpc_module` holds them. Call `init_defaults()` unconditionally at start; it is
  idempotent and seeds only what is absent. Defaults: chain 1, 11155111 (Sepolia) and 560048
  (Hoodi), all on publicnode.com and all from one operator. The fresh scope is `mainnets`.
  Configure with `set_chain_config(id, {endpoint, proxy?, proxyRequired?, timeoutSecs?, verifiedProxyMode?, …})`,
  `patch_chain_endpoint`, `set_chain_enabled` and `set_network_scope("mainnets"|"testnets"|"both")`.
  `eth_rpc_ui` is the intended editor. Events: `chain_config_changed`, `chain_enabled_changed`,
  `network_scope_changed`, `verified_proxy_mode_changed` [rpc-readme].
- **Verified proxy.** Each chain has `verifiedProxyMode` `"off"|"required"`; only an explicit
  `"off"` lowers it. When required and the proxy is unusable, reads return
  `code:"verified_blocked"` and `tx_sender` *holds* sends. `verified_proxy_module` is configured
  separately with `configure({network:"mainnet"|"sepolia"|"hoodi", trustedBlockRoot, executionApiUrls (must support eth_getProof), beaconSource?, beaconApiUrls?,…})`.
  By default (`beaconSource: "module"`) it reads the enabled providers' URLs from
  `beacon_api_module` at `start()` and fetches with its own HTTP client, so `beacon_api_module`'s
  failover does not apply to it [vp-readme] [vp-readme-beacon].
- **Beacon providers.** `beacon_api_module` holds per-chain consensus-layer providers with
  failover (a provider failing three times in a row is tried last for a minute; a head update more
  than 64 slots behind counts as a failure). `init_defaults()` seeds lodestar (chainsafe) over
  https plus nimbus fallbacks over plain http, for chains 1, 11155111 and 560048; plain-http
  providers are never used for `finalized_header`. Providers can withhold light-client data but
  not forge it [ba-readme].
- **Tor / SOCKS.** Set per chain with `proxy` (`socks5h://` / `socks5://` / `http(s)://`) and
  `proxyRequired: true`, which refuses rather than sending in the clear, on `eth_rpc_module` and
  `beacon_api_module`. `token_list_module.configure({proxy, proxyRequired,…})` does the same for
  list downloads. `verified_proxy_module` has no proxy option (no match for "socks" in its
  source): its execution and beacon traffic go direct, and `start()` **refuses** a chain whose
  `beacon_api_module` config sets `proxy` or `proxyRequired` rather than send that traffic in the
  clear [vp-readme-beacon].
- **On disk (Basecamp).** `<AppDataLocation>[Dev]/module_data/<module>/<instance-id>/` [bc-paths].
  - keystore: `keystore/v2/` with `a_<32 hex>.json` vaults (named at random, 0600), `groups/<id>.json`
    (derivation keys, kept phrases, device wallets' database keys), `index.sealed.json`
    (per-seed records under the keystore's `data_key`), `index.pending.json`, `seeds.json`,
    `device-wallets.json`, `.lock`. An older build's `keystore/` is not read until
    `move_older_keystore` [ks-specs-layout] [ks-specs-sealed]
  - signer manager: `unlock/seeds.json`, `unlock/passwords.json`
  - keycard_module: `accounts.sealed.json`, `cards.json`, `wallet_names.json`, `pairings.json`,
    `trusted_cards.json`; keycard_shell_module: `accounts.sealed.json`
  - tx_sender: history sealed per wallet, files named by an HMAC of the address; plain
    `history/<address>.json` from earlier builds is not read [tx-locked]
  - eth_wallet_backend: `contacts.json`, `settings.json`, sealed under profile keys
  - eth_rpc: `chains.json`, `registry.json`; beacon_api: its own store; token_list:
    `list_config.json`, `enabled_tokens.json`; verified_proxy: `config.json`,
    `lc-checkpoints/`, plus the env var `VERIFIED_PROXY_MODULE_CONFIG`
  - **Not persisted:** both modules' roles, the approval and access queues, account unlocks, and
    unlocked wallets' keys.

## 9. Gotchas and open questions

1. **Two ungated, total, in-memory `configure` calls.** The manager's and the keystore's. Whoever
   calls last decides; any restart silently restores the defaults, which drops `evm_signer_cli` /
   `evm_keystore_cli`. Upstream calls the exposure deliberate and temporary; no fix exists at
   these commits. A keystore `configure` that omits `managers` stops all software signing; a
   manager `configure` that omits `signers` leaves every account without a holder. The
   `evm_signer_cli` README's example names only `keystore_module` as signer, which drops both
   Keycard signers [sc-readme].
2. **An unlock is an oracle for any manager.** A custodian-granted unlock lets whatever holds the
   keystore's `managers` role sign that account's hashes without a password, and that role is
   self-assignable (§5 item 2). Prefer `count`-bounded, short `ttlMs` unlocks, and none at all
   where co-resident modules are not trusted.
3. **The keystore's own approval queue is orphaned.** `keystore_module.request_approval` still
   accepts requests, but `evm_signer_ui` 0.2.1 and `evm_signer_cli` 0.2.1 call only
   `signer_manager_module`, so a request there is never shown and expires after 60 s. Use the
   manager.
4. **Locked wallets look empty.** After every restart, account lists are empty, sends answer
   `code: "locked"`, and approval requests for those addresses are refused until the person
   unlocks the wallet in the Signer. Design for `wallets.unlock`.
5. **Shell limits.** A Shell takes no bare digests and no multi-leg bundles, so Uniswap's
   approve + swap bundle cannot be signed by an account that only a Shell holds.
6. **Doc and code disagree.** Trust the code:
   - The keystore's `.lidl` `approve` says `{ok, signed}`; the code returns `{ok, signed_count}`.
     (The manager's `.lidl` is correct.)
   - The keystore spec says an empty `to` means contract creation and `fee_mode` is
     case-insensitive; the manager, which parses every intent now, requires `create: true`,
     refuses a missing `to`, and only trims `fee_mode` [sm-evm-tx] [ks-specs-unsignedtx].
   - The keystore spec still calls the module a leaf that "calls no other module" and says no
     `unlocked` state exists (security invariant 4). It now calls the manager over
     `logos.wallets/1` and holds custodian-granted unlocks in `signer::Unlocks`
     [ks-specs-memory] [ks-specs-security].
   - The keystore spec's manifest table says version `1.0.0`; the module is `0.2.1`.
   - `uniswap_backend`'s README says `evm_signer_cli` "holds the keystore's approver role"; it
     is the manager's.
7. **Shared cap.** `tx_sender_module` is the manager's requester for every app's sends, so the
   wallet, Uniswap and your module share 4 live approvals. A flood from one app blocks the others
   until those records are rejected, cancelled or expire.
8. **No programmatic accounts.** Non-custodians get no account creation, derivation or xpub.
   `preview_addresses` is Tier D. Making your module a custodian means calling `configure`, which
   is the deliberate exposure the docs warn about.
9. **Signing coverage gaps.** No EIP-191 over binary data and no `eth_sign`. The sender produces
   EIP-1559 only; legacy is possible only through a hand-built `tx` leg. EIP-2930 access lists are
   refused.
10. **Restarts during approval.** In-memory ledgers (the manager's approvals, `tx_sender` jobs
    that hold the receipt) mean a restart while a send awaits approval probably loses it. The
    nonces are re-seeded from history rows only. This is **unverified** end to end.
11. **Verified proxy coverage.** The single `verified_proxy_module` instance is configured for one
    `network`. Whether other chains set to `required` work or report `wrong_chain` is
    **unverified**.
12. **Process boundary.** Same-process `ui_qml` plugins mean the approver boundary is enforced by
    name, not by process. The Signer's sheet is modal only inside its own tab [su-specs-gaps].
13. **Broken links.** The CLI READMEs link to a "Headless operation" section of
    `logos-eth-wallet-backend/README.md` that does not exist at the pinned commit. Use its
    `doctests/headless-send.test.yaml` instead.
14. **Muster's existing EVM code.** Muster already has local EVM signing code
    (`module/src/wallet/evm_sign.nim`, `evm_rpc.nim`). How that maps onto the request/approve
    model above (asynchronous, human-gated, receipt-bound, wallet-locked) has not been designed
    yet.

## References (pinned)

[sm-readme]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/README.md#L1-L36
[sm-moves]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L17-L49
[sm-tiers]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L51-L91
[sm-api]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L93-L144
[sm-holders]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L146-L189
[sm-intent]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L191-L204
[sm-wallets]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L224-L297
[sm-open]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L299-L343
[sm-terms]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L345-L359
[sm-events]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L361-L372
[sm-signers]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L374-L402
[sm-gate]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/gate.rs#L1-L86
[sm-core]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/glue.rs#L615-L622
[sm-glue-settle]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/glue.rs#L548-L554
[sm-limits]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/approval.rs#L31-L39
[sm-refuse]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/approval.rs#L348-L355
[sm-access]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/access.rs#L29-L98
[sm-displayable]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/evm.rs#L100-L122
[sm-evm-tx]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/evm.rs#L131-L173
[sm-sig]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/evm.rs#L259-L272
[ks-readme-signer]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/README.md#L143-L163
[ks-readme-sealed]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/README.md#L68-L74
[ks-specs-configure]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L281-L331
[ks-specs-import]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L353-L404
[ks-specs-signer]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1284-L1357
[ks-specs-unlock]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1377-L1389
[ks-specs-tiers]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1472-L1517
[ks-specs-identity]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1519-L1701
[ks-specs-request]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1764-L1807
[ks-specs-events]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1901-L1945
[ks-specs-layout]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1987-L2037
[ks-specs-sealed]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2177-L2245
[ks-specs-memory]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2290-L2327
[ks-specs-unsignedtx]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2329-L2364
[ks-specs-security]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2703-L2760
[ks-specs-concurrency]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2814-L2835
[ks-gate]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/rust-lib/src/gate.rs#L8-L39
[ks-gate-tiers]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/rust-lib/src/gate.rs#L164-L248
[kcm-readme]: https://github.com/logos-co/logos-keycard-module/blob/b7d385c4418ed23795316af297afd9f964d62e9b/README.md#L1-L22
[kcm-admin]: https://github.com/logos-co/logos-keycard-module/blob/b7d385c4418ed23795316af297afd9f964d62e9b/README.md#L92-L141
[kcm-specs-accounts]: https://github.com/logos-co/logos-keycard-module/blob/b7d385c4418ed23795316af297afd9f964d62e9b/docs/specs.md#L48-L95
[kcm-specs-signing]: https://github.com/logos-co/logos-keycard-module/blob/b7d385c4418ed23795316af297afd9f964d62e9b/docs/specs.md#L97-L124
[kcm-glue]: https://github.com/logos-co/logos-keycard-module/blob/b7d385c4418ed23795316af297afd9f964d62e9b/rust-lib/src/glue.rs#L403-L530
[kcs-readme]: https://github.com/logos-co/logos-keycard-shell-module/blob/a6db30ea90751a8df0201274459d82112890ade9/README.md#L1-L35
[kcs-signing]: https://github.com/logos-co/logos-keycard-shell-module/blob/a6db30ea90751a8df0201274459d82112890ade9/docs/specs.md#L109-L151
[kcs-glue]: https://github.com/logos-co/logos-keycard-shell-module/blob/a6db30ea90751a8df0201274459d82112890ade9/rust-lib/src/glue.rs#L68-L75
[kcu-readme]: https://github.com/logos-co/logos-keycard-ui/blob/4ab5170215cb59d5d2e20344766f76dbc137210e/README.md#L1-L54
[tx-readme]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/README.md#L1-L31
[tx-contract]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/README.md#L33-L162
[tx-locked]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/README.md#L209-L223
[tx-request-send]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/glue.rs#L1196-L1290
[tx-advance]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/glue.rs#L1293-L1472
[tx-budget]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/budget.rs#L13-L66
[su-specs-role]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L11-L49
[su-specs-signs]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L108-L169
[su-specs-wallets]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L171-L262
[su-specs-nopw]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L264-L269
[su-specs-gaps]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L277-L288
[su-autoack]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/src/evm_signer_ui_backend.cpp#L375-L399
[su-events]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/src/evm_signer_ui_backend.cpp#L249-L256
[su-view-intent]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/qml/SignerView.qml#L168-L207
[sc-readme]: https://github.com/logos-co/logos-evm-signer-cli/blob/2cb46d8d2a8456afa01b26906ffb206d064e26ec/README.md#L16-L234
[kc-readme]: https://github.com/logos-co/logos-evm-keystore-cli/blob/c6db2ad320f6e14d938d63d5d3fe4977ec909ca5/README.md#L1-L94
[kui-readme]: https://github.com/logos-co/logos-evm-keystore-ui/blob/f192df8e9f06797dee865c9ca98c49ce7262cfce/README.md#L106-L115
[wb-readme]: https://github.com/logos-co/logos-eth-wallet-backend/blob/23b6423b25f9b367e6eb709d6fc30e9e25a9496f/README.md#L26-L66
[wui-intent]: https://github.com/logos-co/logos-eth-wallet-ui/blob/6a436075feaf69da386e8223725aa42d4ac3b7e6/src/eth_wallet_ui_intent.h#L46-L155
[wui-askapprove]: https://github.com/logos-co/logos-eth-wallet-ui/blob/6a436075feaf69da386e8223725aa42d4ac3b7e6/src/qml/EthWalletView.qml#L157-L212
[ub-readme]: https://github.com/logos-co/logos-uniswap-backend/blob/d1cc6d15224192ae1bc96ba47bd0172c335fa3c0/README.md#L29-L98
[rpc-readme]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/9590ff37ab4a93f579fb71a3de35cff9139633ac/README.md#L1-L102
[ba-readme]: https://github.com/logos-co/logos-evm-beacon-api-module/blob/d0ac27ddbed65089a54e45a5c7b805891c4c0e47/README.md#L1-L73
[vp-readme]: https://github.com/logos-co/logos-verified-proxy-module/blob/3c4dd15ffff83f3c85052de4752e37b07532556a/README.md#L1-L95
[vp-readme-beacon]: https://github.com/logos-co/logos-verified-proxy-module/blob/3c4dd15ffff83f3c85052de4752e37b07532556a/README.md#L146-L213
[bc-intents-overview]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md#L27-L54
[bc-intents-providers]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md#L52
[bc-intents-calling]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md#L158-L178
[bc-main-policy]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/main.cpp#L359-L375
[bc-paths]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/utils/LogosBasecampPaths.h#L35-L67

The link definitions above are invisible when rendered; each bracketed tag in the prose is a
clickable permalink. Tag prefixes map to repositories and commits as follows:

| tag | target |
|---|---|
| sm-* | `logos-co/logos-signer-manager-module@152c96d` (`README.md`, `docs/specs.md`, `rust-lib/src/{gate,glue,approval,access,evm}.rs`) |
| ks-* | `logos-co/logos-evm-keystore-module@de0b8a1` (`README.md`, `docs/specs.md`, `rust-lib/src/gate.rs`) |
| kcm-* / kcs-* / kcu-* | `logos-keycard-module@b7d385c`, `logos-keycard-shell-module@a6db30e`, `logos-keycard-ui@4ab5170` |
| tx-* | `logos-co/logos-evm-tx-sender-module@f1754c3` (`README.md`, `rust-lib/src/{glue,budget}.rs`) |
| su-* / sc-* / kc-* / kui-* | `logos-evm-signer-ui@4b4b196`, `logos-evm-signer-cli@2cb46d8`, `logos-evm-keystore-cli@c6db2ad`, `logos-evm-keystore-ui@f192df8` |
| wb-* / wui-* / ub-* | `logos-eth-wallet-backend@23b6423`, `logos-eth-wallet-ui@6a43607`, `logos-uniswap-backend@d1cc6d1` |
| rpc-* / ba-* / vp-* | `logos-evm-eth-rpc-module@9590ff3`, `logos-evm-beacon-api-module@d0ac27d`, `logos-verified-proxy-module@3c4dd15` |
| bc-* | `logos-co/logos-basecamp@f2fae63` (tag `0.3.2`) |
