# Key custody across chains

**Pinned at:** Basecamp 0.4.2 (`12e3506`, 2026-12-11), catalog index of 2026-12-19 (2026-12-19T10:20Z). This stack: signer_manager_module 0.2.2 (`8ed1bd9`), keycard_module 0.2.1 (`b810e62`), keycard_shell_module 0.2.1 (`099d33c`), keycard_ui 0.2.1 (`4927236`). Read for the cross-chain summary: keystore_module 0.2.2 (`9b92401`), tx_sender_module 0.2.1 (`37629bb`), evm_signer_ui 0.2.2 (`56c343b`), evm_signer_cli 0.2.2 (`ade6b0d`), bitcoin_wallet_core_module 0.2.2 (`89b7861`), bitcoin_wallet_backend 0.2.1 (`7de31b9`), bitcoin_wallet_ui 0.2.1 (`58d51e9`), zcash_wallet_core_module 0.2.2 (`e35a68b`), zcash_wallet_backend 0.2.2 (`510e9c3`), zcash_wallet_ui 0.2.2 (`be28f14`), monero_wallet_core_module 0.2.2 (`77e558a`), monero_wallet_backend 0.2.1 (`96916f1`), monero_wallet_ui 0.2.1 (`f7ed5df`), monero_wallet_cli 0.2.1 (`2552c9a`), lez_core 0.8.1 (`6f12c25`).

Also read: [`logos-signer-interface`](https://github.com/logos-co/logos-signer-interface) at
`d8cfff8`, the `signer.lidl` and `wallets.lidl` the signer manager is built against (its
`flake.lock`). Every claim below was read at these commits, not at HEAD, and links go to the
source at the pinned commit. **unverified** marks anything not confirmed in code. The chain pages
go deeper: [evm-wallet.md](evm-wallet.md), [bitcoin-wallet.md](bitcoin-wallet.md),
[zcash-wallet.md](zcash-wallet.md), [monero-wallet.md](monero-wallet.md) and
[blockchain-lez.md](blockchain-lez.md).

Read this before using the official wallet modules as the key-management backend of another
module (the motivating case is Muster). It says who holds each chain's keys, how a signature gets
approved, what a co-resident module can do without asking, and which calls a third-party module
should make.

## What changed in Basecamp 0.4.2

Read from the index, the release notes and the source, **not run**.

- **Everything here installs from the catalog.** Basecamp 0.4.2 installs a package under the
  name of a catalog package, or of an app's `<app>_backend`, only if a Logos key signed it,
  dependencies included ([#643](https://github.com/logos-co/logos-basecamp/pull/643),
  [installer-common#23](https://github.com/logos-co/basecamp-installer-common/pull/23)). In the
  2026-12-15 index every package on this page has a latest release signed with the current key,
  and so does every dependency it resolves to. `signer_manager_module` 0.2.2 is now published,
  signed, so `evm_signer_ui` 0.2.2 and `evm_keystore_ui` 0.2.1, which need `~0.2.2`, install too.
  The Zcash and Monero packages (0.2.1) and `lez_core` (0.8.1) were re-released signed. On the
  2026-12-11 index the only manager was the unsigned 0.2.1, so nothing that needs it installed, and
  no wallet on this page did. No developer build is needed for this stack any more.
- **The apps' backends are core modules.** `keycard_ui` 0.2.1, `evm_signer_ui` 0.2.2,
  `evm_keystore_ui` 0.2.1, `bitcoin_wallet_ui` 0.2.1, `zcash_wallet_ui` 0.2.1 and
  `monero_wallet_ui` 0.2.1 set `"backend": "module"`: each app's backend runs as the core module
  `<app>_backend` and calls under that name. The gates moved with them, and each refuses the app's
  view like any other caller: `keycard_module` 0.2.1's `administer` admits `keycard_ui_backend`
  ([admin.rs L15-L23](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/rust-lib/src/admin.rs#L15-L23)),
  `signer_manager_module` 0.2.2's default approver is `evm_signer_ui_backend` and its default
  custodian `evm_keystore_ui_backend`
  ([gate.rs L4-L14](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/gate.rs#L4-L14)),
  `keystore_module` 0.2.2's default custodian is `evm_keystore_ui_backend`
  ([gate.rs L11-L15](https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/rust-lib/src/gate.rs#L11-L15)),
  and `bitcoin_wallet_backend` 0.2.1's is `bitcoin_wallet_ui_backend`
  ([gate.rs L6-L12](https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/rust-lib/src/gate.rs#L6-L12)).
  `zcash_wallet_backend` 0.2.1 and `monero_wallet_backend` 0.2.1 give both their roles to
  `zcash_wallet_ui_backend` and `monero_wallet_ui_backend`
  ([zcash gate.rs L8-L17](https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/gate.rs#L8-L17),
  [monero gate.rs L8-L23](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/gate.rs#L8-L23)).
  The Bitcoin, Zcash and Monero backends read a saved `roles.json` that names the app's view as
  naming its backend.
- **Intents go through `intents_module`.** The Signer, keys and Keycard apps now answer
  `evm.signing.approve`, `wallets.unlock`, `keystore.accounts.open` and `evm.accounts.manage` only
  from their backends' `deliver()`. A request raised from QML gets no answer from the Signer, and
  Basecamp ends it as `timeout`
  ([evm_signer_ui specs.md L310-L342](https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L310-L342)).
  From 0.2.1 the Zcash and Monero apps do the same for their `*.wallet.unlock` and
  `*.accounts.manage`
  ([zcash_wallet_ui README L90-L103](https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/README.md#L90-L103),
  [monero_wallet_ui README L93-L99](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L93-L99)).
  See point 5 of [the shared model](#the-shared-model).
- **Another module can put a Monero send in front of the person.** `monero_wallet_ui` 0.2.1
  provides `monero.wallet.review_send { requestId }` for a send the asking module prepared itself,
  and `monero_wallet_backend` 0.2.1 records who prepared each send and lets only that module or an
  approver cancel it. See [Monero](#monero-monero-walletmd) below.
- **Keycard on Linux** loads the host's pcsc-lite at runtime and says why no reader shows
  (`keycard_module` 0.2.1, below).

## What changed since Basecamp 0.3.2

- **The signer manager is new.** [`signer_manager_module`](../modules/signer_manager_module/README.md)
  sits between every EVM and Bitcoin requester and the modules that hold keys. It holds no keys.
  The Signer app (`evm_signer_ui`, since 0.2.1) talks only to the manager, and `tx_sender_module`
  asks the manager, not the keystore, for approval.
- **Hardware signers ship.** [`keycard_module`](../modules/keycard_module/README.md) (a bare
  Keycard in a smart-card reader) and [`keycard_shell_module`](../modules/keycard_shell_module/README.md)
  (a Keycard Shell over USB), managed in one app, [`keycard_ui`](../modules/keycard_ui/README.md).
  They hold EVM and Bitcoin accounts only.
- **Bitcoin and Zcash wallets are in the catalog.** Bitcoin holds no keys and signs through the
  manager. Zcash holds its own keys and does not use the manager.
- **Wallet data is sealed per seed.** A module asks the manager for its own key to a wallet's
  data (`data_key`). The manager releases it once the person unlocks that wallet in the Signer app.
- **LEZ encrypts its storage** under the wallet password when one is given (`lez_core` 0.8.1).
- **Monero is unchanged in shape:** wallet2 in-process, password-based, no manager.

## What exists

| Chain | Key holder (the only module with secrets) | Coordinator a caller should use | Human approval surface | Headless approval | Signer manager |
|---|---|---|---|---|---|
| Ethereum / EVM | [`keystore_module`](../modules/keystore_module/README.md) (scrypt files), or a Keycard / Keycard Shell | [`tx_sender_module`](../modules/tx_sender_module/README.md) for transactions; `signer_manager_module.request_approval` for messages, EIP-712 and digests | [`evm_signer_ui`](../modules/evm_signer_ui/README.md) (intent `evm.signing.approve`) | [`evm_signer_cli`](../modules/evm_signer_cli/README.md) + an operator | yes |
| Bitcoin | the same signers: `keystore_module` (`import_bitcoin`), a Keycard, a Keycard Shell. [`bitcoin_wallet_core_module`](../modules/bitcoin_wallet_core_module/README.md) is watch-only | [`bitcoin_wallet_backend`](../modules/bitcoin_wallet_backend/README.md) (`request_send`) | `evm_signer_ui` (`evm.signing.approve` for the send, `wallets.unlock` to consent to an open) | `evm_signer_cli` | yes |
| Zcash | [`zcash_wallet_core_module`](../modules/zcash_wallet_core_module/README.md): librustzcash, phrase sealed under the wallet password | [`zcash_wallet_backend`](../modules/zcash_wallet_backend/README.md) (`prepare_send` → `approve_send`) | [`zcash_wallet_ui`](../modules/zcash_wallet_ui/README.md) (no "review this send" intent) | [`zcash_wallet_cli`](../modules/zcash_wallet_cli/README.md) | **no** |
| Monero | [`monero_wallet_core_module`](../modules/monero_wallet_core_module/README.md): wallet2 via monero_c, in-process | [`monero_wallet_backend`](../modules/monero_wallet_backend/README.md) (`prepare_send` → `confirm_send`) | [`monero_wallet_ui`](../modules/monero_wallet_ui/README.md) (intent `monero.wallet.review_send`, for a send the asking module prepared) | [`monero_wallet_cli`](../modules/monero_wallet_cli/README.md) | **no** |
| LEZ | [`lez_core`](../modules/lez_core/README.md): BIP39 key tree, storage encrypted under a non-empty password | `lez_core` directly. One wallet per process, shared by every caller | **none**: no consent step; every spending method is ungated | n/a | **no** |

All of these come from the default catalog; none is bundled in Basecamp, and on Basecamp 0.4.2
all of them install from the 2026-12-15 index ([above](#what-changed-in-basecamp-042)).
A Keycard can hold EVM and Bitcoin keys only: Zcash, Monero and LEZ keep keys in their own core
modules, so no hardware signer covers them in this release.

## The signer manager

`signer_manager_module` takes signature requests from any named module, shows them to a person
through the Signer app, and has the account's **signer** sign. It holds no keys. It reads, renders
and commits to every request, computes every digest itself, and checks every signature against
the account's public material before anyone can collect a result
([specs.md L5-L15](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L5-L15)).
Its approval API keeps `keystore_module`'s method names and shapes, so a requester or approver that
moves to it changes only the module it calls.

The contract is [`signer_manager_module.lidl`](../modules/signer_manager_module/signer_manager_module.lidl);
the doc comments are in [`interface.rs`](../modules/signer_manager_module/interface.rs). The
upstream reference is [`docs/specs.md`](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md).

### The signer abstraction: `logos.signer/1`

A signer is any module that implements
[`signer.lidl`](https://github.com/logos-co/logos-signer-interface/blob/d8cfff84327c9b2b5cdb9702d1c4217cad567cee/signer.lidl):
`signer_info`, `signer_accounts`, `sign` / `sign_status` / `sign_result` / `cancel_sign`, the four
`unlock_key*` calls, and the events `signer_accounts_changed`, `signer_changed` and `sign_progress`.
The manager binds one client per configured name at runtime through its `interface_dependencies`
([glue.rs L503-L530](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/glue.rs#L503-L530)).

`signer_info` says what the signer is
([interface.md L35-L46](https://github.com/logos-co/logos-signer-interface/blob/d8cfff84327c9b2b5cdb9702d1c4217cad567cee/docs/interface.md#L35-L46)):
its `kind`, the `families` it holds (`evm`, `bitcoin`, `bitcoin_taproot`), its `requestKinds`,
whether it `showsRequest` on its own screen, and what it `collects` (`password`, `pin` or nothing).
That splits signers in two:

| | Signs | The person reviews on | Examples |
|---|---|---|---|
| **Hash signer** (`requestKinds: ["hash"]`, no screen) | the 32-byte digests the manager computes | the Signer app only, in the manager's own words | `keystore_module` (collects the password), `keycard_module` (collects the PIN) |
| **Whole-request signer** (`showsRequest: true`) | the request itself: `evm_transaction`, `evm_message`, `evm_typed_data` or `btc_psbt` | its own screen | `keycard_shell_module` (collects nothing) |

A whole-request signer is refused a bare digest, a request of several legs, or a kind it doesn't
list, before anyone is shown it
([specs.md L387-L391](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L387-L391)).
Either way the signer answers with signatures only, and the manager builds the signed transaction,
65-byte signature or PSBT itself.

Defaults ([gate.rs L4-L14](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/gate.rs#L4-L14)):
the signers are `keystore_module`, `keycard_shell_module`, `keycard_module`, in that order.
`keystore_module` is a hard dependency; the two Keycard modules are `optional_dependencies`, loaded
with the manager when installed. The QR signer (`qr_signer_module`) is not in this release and not
a default. A signer gets 3 s to answer `signer_info` and 20 s for anything else
([glue.rs L216-L218](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/glue.rs#L216-L218));
one that doesn't answer offers nothing and rests for 30 s
([specs.md L86-L90](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L86-L90)).

### How a request reaches the signer app

From [specs.md L17-L50](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L17-L50)
and [glue.rs L650-L680](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/glue.rs#L650-L680):

1. **Request.** A named module calls `request_approval(intent_json)` and gets `{ ok, handle,
   receipt, state: "offered" }` at once. The intent is `{ address | group, purpose?, legs }`. Legs
   are `tx` (`chain_id`, `tx`), `message` (`text`), `digest` (`digest`, `purpose`), `typed_data`
   and `psbt` (`network`, `psbt` in base64). An EVM request names `address`; a Bitcoin request
   names `group`, carries exactly one `psbt` leg and may bring the wallet's `xpub`
   ([specs.md L194-L207](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L194-L207)).
   The manager parses it once, finds every signer holding the account, and refuses here anything no
   holder can take. `approval_offered(handle)` fires.
2. **Show.** The requester's app asks for `evm.signing.approve { handle }`, which opens
   `evm_signer_ui`. From 0.2.2 the Signer takes it only through `intents_module`, so the ask comes
   from the requester's app backend ([the shared model](#the-shared-model), point 5). The Signer's
   backend, `evm_signer_ui_backend`, the configured approver, calls `pending` and
   `acknowledge(handle)` and gets the manager's lines, the requester's claim kept apart from them,
   a `bundle_id` commitment to echo back, the signer it goes to and what that signer `collects`,
   and every holder of the account (`signers`, each with `canTake` and `why`). The person may pick
   another holder with `choose_signer`.
3. **Approve.** `approve(handle, bundle_id, password)` re-derives the commitment, computes one
   digest per item (EIP-155/1559 transaction hashes, EIP-191, EIP-712, or BIP143/BIP341 sighashes),
   and calls the signer's `sign`, passing the password or PIN only when one was typed
   ([glue.rs L807-L834](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/glue.rs#L807-L834)).
   A device answers with a job: the record moves to `signing` (`approval_progress`) until the
   person confirms (`approved`), refuses on the device (`rejected`), or it fails (back on screen).
4. **Check.** Every signature must recover to the EVM account, or verify against the key at that
   input's path derived from the account's xpub. A wrong answer puts the request back on screen.
   `approve`'s refusals carry the signer's `code`: `wrong_secret`, `locked`, `unavailable`, or the
   manager's own `signer_changed`; the request stays on screen for all of them.
5. **Collect.** The requester polls `approval_status(handle, receipt)` (`offered`, `rendered`,
   `signing`, `settled`), then `fetch_result` and `ack_result`. Events don't cover every terminal
   state, so poll.

Limits ([approval.rs L31-L39](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/approval.rs#L31-L39)):
4 pending requests per requester and 16 in all; an intent of at most 64 KiB; an offer nobody
acknowledges settles `expired_no_ack` after 60 s, with no deadline once claimed; a settled record is
kept for 120 s. `message` text must be displayable and at most 8 KiB
([evm.rs L101-L108](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/evm.rs#L101-L108)).
The commitment's domain tag is `logos-signer-manager-approval-v1`.

**PSBTs are single-key only.** The manager refuses, before anything is shown, any input already
signed, any taproot script path, and any input with a `redeem_script` or `witness_script`
([psbt.rs L232-L249](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/psbt.rs#L232-L249)),
plus inputs the wallet can't sign, a native segwit input without its previous transaction, a
sighash other than ALL (or DEFAULT for taproot), a coin spent twice, and a network mismatch
([specs.md L209-L225](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L209-L225)).
It computes change and the fee itself. Multisig and partially signed PSBTs cannot go through it.

### One account, several signers

The same seed can sit in the keystore, a Keycard and a Shell. The manager groups holders by what
the account is (an EVM address; for Bitcoin, a `btc_` hash over family, chain, chain code and
public key) and ranks them: the keystore first, then connected devices (a reader before USB), then
QR wallets, then devices that aren't connected; ties go by configured signer order
([specs.md L149-L192](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L149-L192)).
`roster` lists each account once with every holder; `accounts` lists each under one holder. Neither
carries an xpub. Only the keystore's copy of an account is ever unlocked for signing without a
secret.

### Wallets, unlocks and data keys

From [specs.md L227-L362](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L227-L362)
and [`wallets.lidl`](https://github.com/logos-co/logos-signer-interface/blob/d8cfff84327c9b2b5cdb9702d1c4217cad567cee/wallets.lidl):

- **A wallet is a seed,** whichever signers hold it. The person unlocks it once per session in the
  Signer app, for every module at once. Nothing stays unlocked past a restart or `lock_wallets`.
- **The unlock key** of a seed is the public key at `m/1280263247'/n'`, which every holder gives
  (`unlock_key`, to the manager alone). Nothing signs under that purpose.
- **A module's data key** is `HKDF-SHA256(seed key, "logos/data/v1", module ‖ 0 ‖ scope ‖ 0 ‖
  generation)`. `data_key({ seed, scope, generation? })` answers the calling module's own key,
  by its runtime identity, or `code: "locked"`
  ([glue.rs L1132-L1170](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/glue.rs#L1132-L1170)).
  `seed: "profile"` gives a key for data of no wallet, open while any wallet is. Modules re-ask on
  `wallets_changed` and drop what they read on `wallets_locked`. The keystore's index, the Keycard
  modules' account lists and the Bitcoin core's database are all sealed this way.
- **Ways in.** Each wallet has a rule: one or more ways in, each a set of factors (`device`, or a
  named `password:<id>`). "Device only" is the default. `[[]]` leaves the wallet always unlocked,
  which makes its data as readable as plaintext. Passwords are scrypt (N = 2^17, r = 8, p = 1) and
  can be shared across wallets. State lives in `<persistence>/unlock/seeds.json` and
  `passwords.json` (directory 0700, files 0600), with no key in the clear.
- **Opening a Bitcoin wallet for a module.** A module calls `request_open`; the person consents in
  the Signer app once the wallet is unlocked (approver path), or the keys app decides with the
  wallet password (custodian path). The result carries the descriptors, and the wallet is then
  "open" for that module only (`account_descriptors`, `close_account`).
- **Unlocks for signing without a password** (keystore accounts only). `request_unlock({ account,
  ttlMs?, count?, apps?, confirm?, reason? })` asks the custodian; the keys app can also `unlock`
  on its own. The keystore enforces time and count; the manager enforces which apps and whether
  each signature is still confirmed. With `confirm`, the approver approves with no password.
  Without it, a covered request is **signed as it arrives, unseen**: `signed_without_asking` fires
  and `unattended_signatures` lists it. `"*"` (any app) is accepted only with `confirm`
  ([access.rs L87-L91](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/access.rs#L87-L91)).
  A device account has nothing to unlock: `request_unlock` for it is refused. At start the manager
  locks every keystore account, since the terms it kept are gone
  ([glue.rs L616-L636](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/glue.rs#L616-L636)).
  A requester has at most two open or unlock requests pending; one nobody shows within 5 minutes
  expires.

### Who may call what

The manager resolves the caller with `logos_rust_sdk::current_caller()` and admits only a plain
`Module{name}` to any role
([gate.rs L115-L118](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/gate.rs#L115-L118)).
The host anchor (`logosctl`, the shell) is never a named module. A refusal is always
`{"ok":false,"error":"not authorized"}`, whether or not the handle exists. Tiers, from
[specs.md L52-L70](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L52-L70),
checked against `glue.rs`:

| Who | Methods |
|---|---|
| anyone, the host anchor included | `accounts`, `signers`, `caller_identity`, and **`configure`** |
| any named module | `request_approval` (then `approval_status`, `fetch_result`, `ack_result`, `cancel_approval` with the receipt), `roster`, `request_open`, `request_unlock`, `wallets`, `data_key` (its own keys only) |
| a configured **approver** (default `evm_signer_ui_backend`, the Signer app's backend) | `pending`, `acknowledge`, `choose_signer`, `approval_signers`, `approve`, `reject`; the Signer app's wallet settings (`wallet_settings`, `unlock_wallet`, `unlock_progress`, `cancel_unlock`, `lock_wallets`, `set_rule`, `change_keys`, `set_names`, the `*_password` calls); consent to opens |
| a configured **custodian** (default `evm_keystore_ui_backend`, the keys app's backend) | `open_accounts`, `unlock`, `lock`; opens and unlocks with a password |
| approver or custodian | `access_requests`, `acknowledge_access`, `approve_access`, `reject_access`, `unlocked`, `unattended_signatures` |
| a configured **signer** module | `enroll_seed`, and `name_seed` / `forget_seed` for a seed it holds |
| the module a wallet is open for | `account_descriptors`, `close_account` for its own wallet |

`configure({ approvers?, custodians?, signers? })` is **ungated, total and in memory only**
([glue.rs L638-L648](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/glue.rs#L638-L648),
[gate.rs L81-L91](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/gate.rs#L81-L91)).
A role or list it doesn't name is held by nobody, including `signers`. Nothing writes the roles to
disk, so every restart brings back the defaults. `caller_identity()` returns `{ ok, kind,
identity, approvers, custodians, signers }`, everything a `configure` must restate. Upstream calls
the open `configure` a deferred exposure, adding that "a module that names itself a signer can
refuse or stall a request"
([specs.md L92-L94](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L92-L94)).

**The defaults are the apps' backends from 0.2.2.** `evm_signer_ui` 0.2.2 and `evm_keystore_ui`
0.2.1 call from their backends, as `evm_signer_ui_backend` and `evm_keystore_ui_backend`.
`signer_manager_module` 0.2.2 makes those the default approver and custodian and refuses the apps'
views like any other caller
([#25](https://github.com/logos-co/logos-signer-manager-module/pull/25),
[gate.rs L4-L14](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/gate.rs#L4-L14)),
which is why both apps require `~0.2.2`. A 0.2.1 manager refuses both backends: the Signer then
says it is not the approver, shows no request and no wallet, and answers both its intents
`bad_request`
([evm_signer_ui specs.md L26-L37](https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L26-L37)).
The other way round, a Signer or keys app older than these calls from its view and gets nothing
from a 0.2.2 manager. Nothing else changed from 0.2.1 to 0.2.2: the rest of the module is the same
code. Unlike the Bitcoin, Zcash and Monero backends, the manager has no saved roles to carry over
and maps no old view name to its backend: it writes only its unlock state to disk and reads no
roles at load
([glue.rs L616-L621](https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/glue.rs#L616-L621)),
so every restart brings the 0.2.2 defaults. A `configure` that still names `evm_signer_ui` or
`evm_keystore_ui` takes both roles from the backends until the next restart, and `evm_signer_cli`
0.2.2's own setup example does that
([README L19-L20](https://github.com/logos-co/logos-evm-signer-cli/blob/ade6b0db238b8ac5614fe83e21a4538d498abc61/README.md#L19-L20)).
Its `status().hint` restates the roles in force, so on a manager just started it names the
backends. Read from the source, not run.

The keystore, as a signer, gates its side: `sign`, `unlock`, `database_key` and the `unlock_key*`
calls admit only a configured **manager** (default `signer_manager_module`), and `signer_accounts`
(which carries Bitcoin xpubs) only a manager or custodian
([keystore specs.md L1295-L1309](https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1295-L1309),
[gate.rs L229-L249](https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/rust-lib/src/gate.rs#L229-L249)).
The keystore's `configure` is ungated too
([glue.rs L854-L860](https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/rust-lib/src/glue.rs#L854-L860)).
From 0.2.2 its default custodian is the keys app's backend, `evm_keystore_ui_backend`, and the
app's view is refused
([gate.rs L11-L15](https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/rust-lib/src/gate.rs#L11-L15)).
The keystore still has its own `request_approval` queue for old callers, but `evm_signer_ui` (since
0.2.1) calls only `signer_manager_module`, so nothing shows a request left there.

## The Keycard signers

Both modules implement `logos.signer/1`, keep the offered accounts' public material only, and seal
each seed's account list under `data_key({ seed: <key UID>, scope: "accounts" })`, so a locked
wallet's accounts aren't offered. The key UID is the SHA-256 of the card's uncompressed master
public key, the same for a seed on a card in a reader and in a Shell. Each registers a seed it adds
with `enroll_seed`, carrying the unlock key read in the same session, so adding never asks twice.

### `keycard_module`: a bare Keycard in a reader

Contract: [`keycard_module.lidl`](../modules/keycard_module/keycard_module.lidl). Reference:
[docs/specs.md](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/docs/specs.md).

- **Transport:** PC/SC. On Linux, `pcscd` must run, with the reader's driver (`ccid` for most).
  From 0.2.1 the package carries no pcsc-lite: the module loads the host's client library at
  runtime, and `readers()` adds `service` (`ok`, `not_installed`, `not_loadable`, `not_running` or
  `not_allowed`) and the host's `os`, so the Keycard app can say why no reader shows and name the
  install command
  ([specs.md L150-L157](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/docs/specs.md#L150-L157),
  [L227-L233](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/docs/specs.md#L227-L233)).
  Each operation is one session: select, secure channel, verify PIN, commands, reset, so no
  verified PIN outlives it
  ([specs.md L14-L19](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/docs/specs.md#L14-L19)).
- **What it holds:** the offered accounts' public material and the card's key UID, and for an
  applet 3.x card the pairing key its secure channel needs, readable by this user alone. The keys
  stay on the card; the PIN passes from the Signer app through the manager and this module and is
  kept by none of them
  ([specs.md L9-L12](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/docs/specs.md#L9-L12)).
- **Card identity.** An applet 4.0 card proves its identity against Keycard's CA and needs no
  pairing. One no trusted CA signed is refused unless the person trusts that one card
  (`trust_card`) after a counterfeit warning. A 3.x card pairs in one of its slots; the module tries
  `KeycardDefaultPairing` once per unpaired card per session
  ([specs.md L21-L39](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/docs/specs.md#L21-L39)).
- **Accounts.** `add_accounts` with the PIN exports EVM accounts at `m/44'/60'/0'/0/i` and native
  segwit (`m/84'`) or taproot (`m/86'`, applet 4.0 only) Bitcoin accounts
  ([specs.md L48-L72](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/docs/specs.md#L48-L72)).
- **Signing.** `signer_info`: hash only, `showsRequest: false`, `collects: "pin"`. A Keycard has
  **no screen**, so the person relies entirely on the manager's lines in the Signer app, where the
  PIN is typed. `sign` checks every item before touching the card, verifies the PIN first (a wrong
  one is `wrong_secret` with the tries left), and checks every signature before the job settles.
  One request at a time; another is `busy`
  ([specs.md L97-L124](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/docs/specs.md#L97-L124)).
  An applet 4.0 card's alternate PIN opens a decoy wallet; an account offered under one PIN signs
  nothing under the other.
- **Administration.** `administer` (initialize, change PIN/PUK, unpair, generate or load a phrase,
  erase keys, `factory_reset`, card data) admits only the Keycard app's backend,
  `keycard_ui_backend`, or the host anchor; 0.2.0 admitted `keycard_ui`, and the app's view is now
  refused. `factory_reset` needs no PIN on the applet
  ([README L92-L142](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/README.md#L92-L142),
  [glue.rs L527-L547](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/rust-lib/src/glue.rs#L527-L547)).

### `keycard_shell_module`: a Keycard Shell over USB

Contract: [`keycard_shell_module.lidl`](../modules/keycard_shell_module/keycard_shell_module.lidl).
Reference: [docs/specs.md](https://github.com/logos-co/logos-keycard-shell-module/blob/099d33c3670fe0f4de335b081b8981b017b49bef/docs/specs.md).

- **Transport:** USB HID, vendor `0x1209`, product `0x21f7`, following firmware v1.4.0. On Linux the
  device node is root-only until the user installs a udev rule by hand
  ([`linux/70-keycard-shell.rules`](https://github.com/logos-co/logos-keycard-shell-module/blob/099d33c3670fe0f4de335b081b8981b017b49bef/linux/70-keycard-shell.rules));
  installing the package does not do it. The catalog lists a `windows-x86_64` build, but the
  reference says the portable package needs `hid.dll` allowed first
  ([specs.md L205-L212](https://github.com/logos-co/logos-keycard-shell-module/blob/099d33c3670fe0f4de335b081b8981b017b49bef/docs/specs.md#L205-L212));
  whether it works on Windows is **unverified**.
- **What it holds:** no secret. It never sees a PIN: the person enters it on the Shell
  ([specs.md L8-L10](https://github.com/logos-co/logos-keycard-shell-module/blob/099d33c3670fe0f4de335b081b8981b017b49bef/docs/specs.md#L8-L10)).
  Each key export is confirmed on the Shell (two confirmations per Bitcoin account; one per
  connection for EVM, whose `m/44'/60'/0'/0` xpub stays in memory for that connection only).
- **Signing.** `signer_info`: whole requests (`evm_transaction`, `evm_message`, `evm_typed_data`,
  `btc_psbt`), `showsRequest: true`, `collects: "nothing"`. The Shell shows the request on its own
  screen and signs once the person confirms there. The manager still checks every signature over
  its own digests
  ([specs.md L109-L140](https://github.com/logos-co/logos-keycard-shell-module/blob/099d33c3670fe0f4de335b081b8981b017b49bef/docs/specs.md#L109-L140)).
  One request at a time; `cancel_sign` drops the answer but the Shell keeps showing the request
  until its person answers it.
- **Which card is inside.** USB presence doesn't identify the card. On first use of each
  attachment the person confirms the master public key; the root is cached in memory for that
  attachment only and cleared on removal, a changed path, a link failure or restart
  ([README "Signing across connections"](https://github.com/logos-co/logos-keycard-shell-module/blob/099d33c3670fe0f4de335b081b8981b017b49bef/README.md#L66-L88)).

### `keycard_ui` and the two transports together

[`keycard_ui`](../modules/keycard_ui/README.md) is the one Keycard app for both transports
([README](https://github.com/logos-co/logos-keycard-ui/blob/49272364d02e5d4730a4a64902f35ffd8d9fe396/README.md)).
It lists wallets by seed, adds and renames accounts, and runs card administration. It depends on
both modules (`keycard_module ~0.2.1`, as 0.2.0 refuses its backend) and on
`signer_manager_module`, because the manager is lazily loaded and enrolments and forgets were lost
when the Keycard app ran without it
([ADR-0029](https://github.com/logos-co/logos-keycard-ui/blob/49272364d02e5d4730a4a64902f35ffd8d9fe396/docs/adr/0029-keycard-depends-on-signer-manager.md)).
It provides `evm.accounts.manage` (handoff), so another app's "Manage accounts" can open it as well
as the keys app, and asks for `wallets.unlock` for a locked wallet. From 0.2.1 its backend runs as
the core module `keycard_ui_backend` and does both through `intents_module` only: it answers the
hand-off from `deliver()` and asks for the unlock itself, and the view makes no intent call. So it
needs a Signer app that answers `wallets.unlock` from its backend, and reaches only apps that ask
for `evm.accounts.manage` from theirs
([README L45-L75](https://github.com/logos-co/logos-keycard-ui/blob/49272364d02e5d4730a4a64902f35ffd8d9fe396/README.md#L45-L75)).
It holds no keys and signs nothing: signing stays with the manager and the Signer app.

Its "Get a Keycard" and "Get a reader" links copy the address, then pass it to
`Qt.openUrlExternally`
([KeycardView.qml L431](https://github.com/logos-co/logos-keycard-ui/blob/49272364d02e5d4730a4a64902f35ffd8d9fe396/src/qml/KeycardView.qml#L431),
[CardAdministration.qml L258](https://github.com/logos-co/logos-keycard-ui/blob/49272364d02e5d4730a4a64902f35ffd8d9fe396/src/qml/CardAdministration.qml#L258)),
which Basecamp 0.4.2 refuses ([#639](https://github.com/logos-co/logos-basecamp/pull/639)). On
0.4.2 they only copy.

When the same seed is on a card in a reader and in a Shell, the manager routes a request to either.
A matching, paired reader takes priority over a Shell. Only `signer_manager_module` may pass the
`keycardAccount` routing metadata to `sign`
([keycard glue.rs L432-L436](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/rust-lib/src/glue.rs#L432-L436)).
No PIN or pairing is shared between the two modules.

### What the Keycard modules gate

The signer interface says `signer_accounts`, `sign` and `unlock_key` "answer the manager alone"
([interface.md L28-L29](https://github.com/logos-co/logos-signer-interface/blob/d8cfff84327c9b2b5cdb9702d1c4217cad567cee/docs/interface.md#L28-L29)).
Both Keycard modules enforce that **only for `unlock_key*`**
([keycard glue.rs L100-L104](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/rust-lib/src/glue.rs#L100-L104),
[L482-L508](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/rust-lib/src/glue.rs#L482-L508)).
`sign`, `signer_accounts`, `add_accounts`, `remove_account`, `pair`, `change_pin`, `unblock_pin`,
`trust_card` and `forget_card` check no caller
([L380-L474](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/rust-lib/src/glue.rs#L380-L474),
[L580-L642](https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/rust-lib/src/glue.rs#L580-L642));
both specs say "who may call which comes from module identity in the new core". The keystore gates
the same calls (above). What follows is under **Security posture**.

## The shared model

The manager and the Monero, Zcash and Bitcoin backends follow one pattern. Learn it once.

1. **One module holds secrets, and nothing hands them out.** The keystore and the Keycards never
   return a private key; the manager hands no xpub to callers that aren't the wallet's own. The
   Monero core never returns the spend key and reveals the seed only on a password re-check. The
   Zcash core reveals its phrase or viewing key once, after a password check.
2. **Roles, not ACLs.** A coordinator gates its methods by role: an *approver* answers pending
   requests, a *custodian* creates, opens and configures, any *named module* may ask, and some reads
   are open. The default holders are the official apps: since the releases for Basecamp 0.4.2, their
   backends (`<app>_backend`), not their views. `configure` sets the roles and is **total**
   everywhere. It differs in who may call it and whether it lasts:

   | Coordinator | `configure` callable by | Kept across restarts |
   |---|---|---|
   | `signer_manager_module` | anyone | no (memory only) |
   | `keystore_module` | anyone | no |
   | `monero_wallet_backend` | anyone ([glue.rs L527-L532](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L527-L532)) | read from `roles.json` at load |
   | `zcash_wallet_backend` | the custodian ([glue.rs L523-L537](https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L523-L537)) | yes, `roles.json` |
   | `bitcoin_wallet_backend` | the custodian (one role; there is no approver) | yes, `roles.json` |

3. **The runtime attests the caller, not the arguments.** `logos_rust_sdk::current_caller()` gives
   `Unknown | HostAnchor | Module{name} | Derived{parent,leaf} | Operator{name}`. Only a plain
   `Module{name}` can request or hold a role. `HostAnchor` is refused on purpose, so you **cannot
   approve from `logosctl call`**; you go through a `*_cli` relay module. The coordinators expose
   `caller_identity()`; call it from your own module first to check what you authenticate as.
4. **Asynchronous, with a human in the loop.** A request returns a handle (and from the manager a
   one-time receipt) at once, never a result. Poll the status method until it is final.
5. **Intents, not module calls, put a human in front of a request.** A core module passes the
   handle up to its app. Which side of the app asks depends on the provider. The Signer, keys and
   Keycard apps, from their releases for 0.4.2, and the Zcash and Monero apps from 0.2.1, provide
   only through `intents_module`, so ask from your app's backend (`"backend": "module"`) with
   `intents_module`'s `request(intent, params_json)`. A request from QML (`logos.request(...)`)
   never reaches them, and Basecamp ends it as `timeout`. Basecamp opens a catalog app's request
   only just after a click or key press in that app's screen; one from a core module, which has no
   screen, waits unseen and expires after 30 min. So ask in response to the person's click
   ([platform.md](platform.md#intents-between-modules--intents_module)). Declare intents in
   `metadata.json` as objects (`"uses": [{ "intent": "evm.signing.approve" }]`) and bind
   `intents_module`'s contract under `interface_dependencies`, as `bitcoin_wallet_ui` 0.2.1 does
   ([metadata.json](https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/metadata.json)).
   That a bare string array is silently ignored was found in 0.3.2 and is **unverified** in 0.4.0.

## Chain by chain

### EVM ([evm-wallet.md](evm-wallet.md))

`keystore_module` 0.2.2 is a signer behind the manager: scrypt key files, BIP39/32, sealed
index per seed. `tx_sender_module` 0.2.1 asks `signer_manager_module` for one approval over a bundle
of calls ([metadata.json](https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/metadata.json#L9-L16)),
so every app sending through it shares the manager's 4-per-requester limit. An EVM account can also
live on a Keycard or Shell; requesters don't see the difference.

### Bitcoin ([bitcoin-wallet.md](bitcoin-wallet.md))

The core is watch-only (BDK) and "never takes a password, phrase or key"
([README L545-L548](https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L545-L548)).

- **Open.** `open_wallet` sends `request_open` to the manager; `status` shows `openHandle`, and the
  wallet app asks for `wallets.unlock { openHandle }` so the person consents in the Signer app.
  From 0.2.1 the view hands the handle to the app's backend, `bitcoin_wallet_ui_backend`, which asks
  through `intents_module`
  ([BitcoinWalletView.qml L739-L748](https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/qml/BitcoinWalletView.qml#L739-L748),
  [bitcoin_wallet_ui_backend.cpp L1280-L1283](https://github.com/logos-co/logos-bitcoin-wallet-ui/blob/58d51e910f4c1c4918e926b2bc469e9bbb83ada8/src/bitcoin_wallet_ui_backend.cpp#L1280-L1283)).
  The grant brings the descriptors and the wallet's `seed`; the core then opens its SQLCipher
  database with `data_key({ seed, scope: "wallet/<roster key>" })`
  ([README L11-L30](https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L11-L30)).
  A locked seed fails the open. The core's README still names the older `keystore.accounts.open`
  intent here; the app asks for `wallets.unlock`.
- **Send.** Any named module calls `bitcoin_wallet_backend.request_send`
  ([README L89-L103](https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/7de31b9b056ea17c0feaaa08f9b20e92aff5f930/README.md#L89-L103)).
  The core builds the PSBT and sends `request_approval` with one `psbt` leg and the account xpub
  ([manager.rs L130-L134](https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/rust-lib/src/manager.rs#L130-L134)).
  `send_status` shows `approvalHandle`, which the app's backend passes to `evm.signing.approve`.
  On approval the core copies only the signatures onto the PSBT it built, after checking the unsigned
  transaction is the same, verifies them, finalizes and broadcasts
  ([README L475-L492](https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/89b7861430816ed7f69112b1487cbf6234107785/README.md#L475-L492)).
  The core's backend-only paths admit only `bitcoin_wallet_backend`.

### Zcash ([zcash-wallet.md](zcash-wallet.md))

The Zcash wallet **does not use the signer manager** and has no hardware signer. Its only dependency
is `tor_module`; the two local nodes, `zebrad_module` and, since 0.2.2, `zakurad_module`, are
optional. The core holds the keys: a 24-word phrase and a random database key, each sealed with
age's scrypt recipient under the wallet password, and a SQLCipher database ([README L9-L22](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md#L9-L22)).
It answers only `zcash_wallet_backend`. Any named module may `prepare_send`; an approver calls
`approve_send(requestId, password)`, and only then does the core decrypt the phrase, prove, sign and
broadcast ([backend README L35-L43](https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/README.md#L35-L43)).
A preview lives 120 s; one send is open per wallet. From 0.2.1 both roles default to the app's
backend, `zcash_wallet_ui_backend`, and the view is refused; a saved `roles.json` that names
`zcash_wallet_ui` is read as naming the backend
([backend README L9-L11](https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/README.md#L9-L11),
[L28-L31](https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/README.md#L28-L31)).
There is still no "review this send" intent, but a running `zcash_wallet_ui` adopts a send another
module asked for when it isn't already showing one
([zcash_wallet_ui_backend.cpp L295-L303](https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/src/zcash_wallet_ui_backend.cpp#L295-L303)).

Neither local node, Zebra or Zakura, holds keys. The backend's two new settings in 0.2.2,
`set_local_node_module` and `set_pruned_fallback`, are custodian-only like the other server
settings ([gate.rs L160-L178](https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/gate.rs#L160-L178)).
The second is off by default; turned on, the wallet reads history a pruned local node no longer
has from the public servers ([zcash-wallet.md](zcash-wallet.md) §6).

### Monero ([monero-wallet.md](monero-wallet.md))

Unchanged in shape at 0.2.1. The core is wallet2 via monero_c, **in-process**; the password reaches
`openWallet` and is never persisted
([README L7-L10](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/README.md#L7-L10)).
The backend's review "governs broadcast, not signing": the engine signs when it builds the preview
([backend README L17-L18](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/README.md#L17-L18)).
From 0.2.1 both roles default to the app's backend, `monero_wallet_ui_backend`, and the view is
refused; a saved `roles.json` that names `monero_wallet_ui` is read as naming the backend
([backend README L21-L28](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/README.md#L21-L28)).

**A send another module prepared can now go before the person.** The backend records each send's
`requester`, the module that called `prepare_send`, and reports it in `send_status` and
`list_sends`. `cancel_send` is the requester's or an approver's, since request ids are sequential
([backend README L38-L42](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/README.md#L38-L42),
[gate.rs L167-L172](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/gate.rs#L167-L172)).
`monero_wallet_ui` 0.2.1 provides `monero.wallet.review_send { requestId }`. It puts a send that
is still preparing or previewed on its review sheet, "Prepared by <module>", only when the module
that asks is the send's recorded requester; the person confirms or cancels there, and the requester
never confirms
([README L61-L85](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L61-L85),
[monero_wallet_ui_backend.cpp L675-L704](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/src/monero_wallet_ui_backend.cpp#L675-L704)).
It answers ok `{ requestId, txids }` once broadcast, `cancelled`, or `failed`, and `failed` doesn't
prove nothing went out. `monero.wallet.send { address, amount }` (a hand-off) only fills the Send
tab for the person to review. The app follows no other module's send. Read from the source, not
run.

`forget_wallet(name)`, a custodian call, deletes a closed wallet's files through the core's new
`deleteWallet`; the money stays on the chain, reachable only from the phrase or keys
([backend README L30-L36](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/README.md#L30-L36)).

### LEZ ([blockchain-lez.md](blockchain-lez.md))

`lez_core` 0.8.1 is 0.8.0 re-released signed, with no code change (its Windows build now
publishes only the contract). It is built on `logos-execution-zone` v0.4.1. `create_new` and
`open` pass the password to the wallet library
([lez_core_module.cpp L1295-L1310](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L1295-L1310)),
which encrypts the storage under it (Argon2id, then AES-256-GCM) and leaves it plain for an empty one
([lifecycle.rs L125](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/src/wallet/lifecycle.rs#L125),
[encryption.rs L80-L95](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/storage/encryption.rs#L80-L95)).
The wallet UI notes the encryption arrived with `lez_core` 0.6
([LEZWalletBackend.cpp L203](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L203)). `lez_core` still has no roles, no
approval and no per-caller scope: once a wallet is open, any module that can reach it can spend from
it (`transfer_*`, `send_generic_*`, `bridge_withdraw`). Encryption protects the file, not the open
wallet.

## Where they differ

| | EVM | Bitcoin | Zcash | Monero |
|---|---|---|---|---|
| When signing happens | In `approve`, after the person types the password or PIN in the Signer app or confirms on a Shell; or unseen, inside an unlock granted "without asking" | Same as EVM (the manager) | In `approve_send`, with the wallet password | When the preview is **built**. Review gates the broadcast, not the signature |
| Who sees the secret | Keystore password or Keycard PIN: typed in `evm_signer_ui`, passed through the manager to the signer. A Shell's PIN never leaves the Shell | Same as EVM | Wallet password: UI → backend → core | Wallet password: UI → backend → core |
| Can a third party trigger a human review? | Yes: `evm.signing.approve { handle }`, asked through `intents_module` | Yes: the same intent with the core's `approvalHandle` | No intent. A running Zcash app picks it up if idle | Yes, for a send it prepared itself: `monero.wallet.review_send { requestId }`, asked through `intents_module` |
| Can a third party create or open accounts? | No (custodian). Hand off with `evm.accounts.manage` | Opening needs the person's consent (`wallets.unlock { openHandle }`) | No (custodian). `zcash.accounts.manage`, `zcash.wallet.unlock { wallet }`, asked through `intents_module` | No (custodian). `monero.accounts.manage`, `monero.wallet.unlock { wallet }`, asked through `intents_module` |
| Concurrency | 4 pending per requester, 16 in all (the manager) | Same, and one send open per wallet | One send open per wallet | One send in flight per wallet |
| Expiry | 60 s if nobody claims it; none once claimed | Same | Preview expires after 120 s | Preview expires after 120 s |

## Security posture you are inheriting

The role gates separate the **honest** surfaces. They are **not a boundary against other loaded
modules**:

- **Basecamp 0.4.2, like 0.4.0, runs with `--access-policy` off by default.** Any loaded module
  may call any other, except that `package_manager` and `package_downloader` are always restricted
  to Basecamp itself and Package Manager's backend
  ([Basecamp README L439-L481](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L439-L481)).
  `enforce` limits each module to its declared dependencies. The keystore and both Keycard modules
  call back into the manager (`data_key`, `enroll_seed`, `forget_seed`) without declaring it, since
  the manager depends on them. Whether `enforce` admits those calls is **unverified**; if it doesn't,
  sealed wallets never open.
- **Any module can take a role.** `configure` is ungated on the manager and on the keystore. A module
  that names itself the manager's approver can approve requests covered by a confirmed unlock with no
  password, consent to opening Bitcoin wallets, its own `request_open` included (which hands the
  requester the descriptors), and lock every wallet. Whether it can also change a wallet's rule
  without the wallet's factors is **unverified**. One that names itself the keystore's manager can call the keystore's `sign` directly: it
  still needs the password or a live unlock, but it bypasses the manager's per-app scope on unlocks.
  `configure` is also total: `evm_signer_cli`'s own setup example names only `keystore_module` as a
  signer, which drops both Keycard modules until the next restart.
- **Keycard modules answer anyone.** `keycard_module.sign` takes `{ account, items, secret }` from
  any caller, and a bare card signs whatever hash comes with a correct PIN, so a module that learns
  the PIN can sign without the Signer app ever showing anything. `signer_accounts` on both Keycard
  modules returns Bitcoin xpubs, which reveal the wallet's whole history, to any caller, while the
  manager and keystore withhold them. `trust_card`, `pair`, `change_pin` and `unblock_pin` are open
  too. `administer`, including the PIN-free `factory_reset`, is open to the host anchor, so any
  `logosctl` session can wipe an inserted card. A Shell is safer here: it shows and confirms every
  request on its own screen.
- **Unattended unlocks sign unseen.** Inside an unlock granted without confirmation, requests from
  the covered apps settle at once. The only trace is `signed_without_asking` and
  `unattended_signatures`.
- **Monero:** while a wallet is open, the core's `startJob("create_transaction")` and
  `startJob("commit_transaction", { txHandle })` check no caller and take no password, and
  `txHandle`s are sequential (`tx1`, `tx2`, …;
  [wallet_runtime.cpp L805](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L805)).
  From 0.2.1 the core's `deleteWallet(name)` checks no caller either, so any loaded module can
  delete a wallet that isn't open, its `.keys` file included, though the backend keeps
  `forget_wallet` for the custodian
  ([wallet_runtime.cpp L1108-L1141](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L1108-L1141);
  read from the source, not run).
- **The `*_cli` relays don't check their own callers** (`evm_signer_cli`, `monero_wallet_cli`, read
  at their pins). Once an operator enrols one in a role, anyone can drive it, including
  `evm_signer_cli.confirm`, which approves a covered request with no password
  ([glue.rs L28-L32](https://github.com/logos-co/logos-evm-signer-cli/blob/ade6b0db238b8ac5614fe83e21a4538d498abc61/rust-lib/src/glue.rs#L28-L32)).
- **What holds:** every signature is checked by the manager against the account before release, so
  a rogue signer or relay can refuse, stall or reorder, but not forge. The Zcash and Bitcoin
  backends gate `configure` to their custodian and keep roles on disk. The Bitcoin core admits only
  its backend. From 0.2.1 the Monero backend lets only a send's requester or an approver cancel it,
  and the Monero app reviews a handed-over send only for the module that prepared it. On Basecamp
  0.4.2 a package under a catalog package's name or an app's `<app>_backend` installs only if
  Logos signed it, so a gate that checks such a name (`keycard_ui_backend`,
  `signer_manager_module`, `bitcoin_wallet_backend`) can't be met by installing a look-alike, except
  in a developer build. `configure` needs no name at all.

If Muster becomes the place people approve multi-party transactions, design for this: assume a
co-resident module can see and cancel requests, take roles, and read Keycard xpubs, and never let a
status reply stand in for the person's own confirmation.

## Using these as another module's key backend (Muster)

**Before any of this:** call `signer_manager_module.caller_identity()` from the Nim module and check
it reports `kind: "module"` with Muster's name. Whether `lp_client_create(…)` from Nim yields
`Module{muster_module}` is **unverified**. Then check
[guides/compatibility.md](../guides/compatibility.md) for the SDK generation Muster must be built
against to load next to the 0.2.x modules, and
[guides/calling-official-modules.md](../guides/calling-official-modules.md) for the calls. On
Basecamp 0.4.2 everything below installs from the 2026-12-15 index
([above](#what-changed-in-basecamp-042)), so no developer build is needed to test against it.

- **EVM transaction:** `tx_sender_module.send` gives `{ requestId, handle }`. Muster's app backend
  (`muster_ui_backend`) asks for `evm.signing.approve { handle }` through `intents_module`, from the
  person's click ([point 5](#the-shared-model)), then you poll `send_status(requestId)` until `final`. **The poll
  is what broadcasts.** Never sign `tx` legs yourself; that bypasses the device's only nonce ledger.
  This works unchanged whether the account is in the keystore, on a Keycard or on a Shell.
- **EVM message / EIP-712 / digest:** `signer_manager_module.request_approval({ address, purpose,
  legs })` gives `{ handle, receipt }`. Ask for `evm.signing.approve { handle }` the same way, then
  `approval_status` → `fetch_result` → `ack_result`. The receipt is returned **once**; keep it in
  memory and never log it. This used to be `keystore_module.request_approval`; the Signer app (since
  0.2.1) no longer reads that queue. A Shell can't take a bare `digest` leg or several legs, so prefer one
  `message` or `typed_data` leg if Shell users matter.
- **Bitcoin payment:** `bitcoin_wallet_backend.request_send({ recipients, … })` gives a
  `requestId`. Poll `send_status` for `approvalHandle`, ask for `evm.signing.approve` with it, and poll
  to the end. It pays from the wallet the backend has open.
- **Bitcoin PSBT that Muster builds itself:** the manager signs only single-key native segwit and
  taproot key-path inputs of one wallet, none already signed. **Multisig and partially signed PSBTs
  are refused** (see above). A multi-party coordinator cannot use the official signers for its own
  scripts in this release. To sign a single-sig PSBT directly, Muster needs the wallet opened for it
  (`request_open`, then `account_descriptors`) and names it by `group`.
- **Zcash payment:** `zcash_wallet_backend.prepare_send({ recipients | uri })`, then poll
  `send_status`. Nothing raises the Zcash app for you; the person approves there if it is running,
  or a headless operator does through `zcash_wallet_cli`. Muster can't make itself the approver:
  `configure` needs the custodian, so an operator writes `roles.json`, naming
  `zcash_wallet_ui_backend` too if the app should keep its roles. The approver handles the wallet
  password.
- **Monero payment:** from 0.2.1, Muster's app backend calls
  `monero_wallet_backend.prepare_send({ address, amountXmr })` and then, from the person's click,
  asks for `monero.wallet.review_send { requestId }` through `intents_module`. The same module must
  do both: the app takes a send only from the module the backend recorded as its requester. The
  person checks and confirms in `monero_wallet_ui`, which needs the wallet open, and Muster never
  sees the password. Prepare right before asking (a preview expires after 120 s) and `cancel_send`
  on any refusal, since the backend holds one send in flight. On `failed`, read
  `send_status(requestId)` and the history before preparing again. Read from the source, not run.
  Otherwise Muster becomes the approver (`configure`, or ship a `roles.json`) and draws its own
  review screen, or a human uses `monero_wallet_cli`. To have the person open a wallet without
  Muster seeing the password, ask for `monero.wallet.unlock { wallet }` the same way, so the person
  unlocks in `monero_wallet_ui`. For receiving, `create_subaddress` per request, then poll
  `history()` and match on `account` + `subaddrIndex` (as of 0.3.2; see
  [monero-wallet.md](monero-wallet.md)).
- **LEZ:** `lez_core` directly. **Probe before you open:** if `get_sequencer_addr()` or
  `list_accounts()` is non-empty, a wallet is already open, and it may be the person's. An
  "`open()` failed, so `create_new()`" fallback silently operates on someone else's wallet. The
  catalog still has two `lez_core` lines one install can't serve: the wallet UI and explorer want
  `>=0.8.0`, the DEX, token and oracle packages exactly `0.4.3`
  ([blockchain-lez.md](blockchain-lez.md)).
- **Muster's own data:** don't invent a password scheme. Ask the manager for
  `data_key({ seed: "profile", scope: "muster" })` (or a wallet's `seed` for per-wallet data), seal
  with it, ask again on `wallets_changed`, and drop what you read on `wallets_locked`. If it answers
  `locked`, ask for `wallets.unlock` (optionally `{ seeds }`) through `intents_module` so the person
  unlocks in the Signer app.
- **Batch signing without a prompt each time:** `request_unlock({ account, ttlMs, count, apps:
  ["muster_module"], confirm: true, reason })`, decided by the custodian in the keys app
  (`evm_keystore_ui` provides `keystore.accounts.open { handle }` for this, per its card; from
  0.2.1 through `intents_module` only). Keystore
  accounts only; a device account can't be unlocked. Prefer `confirm: true`: without it, requests are
  signed unseen.
- **Muster as a signer:** a module that implements `logos.signer/1` and is listed in the manager's
  `signers` gets requests for the accounts it offers, and the manager checks its signatures like any
  other's. That is the route for a key Muster itself controls, but listing it takes an operator's
  `configure`, which must restate every other signer and role.
