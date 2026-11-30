# Calling an official module from your own module

How a third-party Logos module depends on, and calls, a module from the Basecamp 0.3.2 catalog: what to declare, how to get the contract, the call and event patterns in each SDK, what the callee learns about you, and when to hand the user to another app's UI instead. It ends with Muster as a worked example.

**Verified against** (2026-10-14, partly re-checked 2026-11-30): Basecamp `0.3.2` ([f2fae63][bc]), logos-module-builder `0.3.3` (`3a64943f`, which builds Basecamp 0.3.2's bundled package_downloader; its package-manager-ui and modules_state build from the pre-tag commits `fc31329d`/`3818566d`; 0.3.2 → 0.3.3 is lock-only), logos-cpp-sdk `3bf5365c`, logos-rust-sdk `040e94e8`, logos-protocol `0.9.0` (`9d59f5de`), liblogos `00f19ef8`, corpetty/logos-nim-sdk `6077eb7`, capability_module `1a1b8b5a` (unchanged), keystore_module `de0b8a1`, signer_manager_module `152c96d`. Everything marked **unverified** was not checked. **Re-checked on 2026-11-30** against the registry and the catalog index of that day (`generatedAt` 2026-11-30T12:29:49Z), from the contracts, specs and sources at those pins: the signing layer, which split on 2026-11-28 into the keyless signer_manager_module 0.2.1 (it takes signature requests and has each account's signer sign) and keystore_module 0.2.1 as one of those signers, everywhere this guide names it (§0, §1, §2, §3 samples, §4, §5, §6, §7.2); tx_sender's requester path (now the signer manager); the Monero 0.2.0 rows in §5 and §7.3; the intents table in §6; and the pin-a-range note in §1. Basecamp is still `0.3.2` (the `0.4.0-rc.3` of 2026-11-29 is a pre-release), and `0.3.3` is still the newest builder release (`gh release list`), so the SDK and builder pins above stand. Everything else (the SDK surfaces and wrappers, caller attribution, the install and load flow, and the Muster citations at `fff01af`) is as of 2026-10-14. First written 2026-10-01 against Basecamp 0.3.1 (`aeb8192`).

Related pages:

- [`compatibility.md`](compatibility.md): which SDK and builder revisions must line up before any of this works.
- [`../stacks/evm-wallet.md`](../stacks/evm-wallet.md), [`../stacks/monero-wallet.md`](../stacks/monero-wallet.md), [`../stacks/key-custody.md`](../stacks/key-custody.md): the wallet stacks themselves.
- `../modules/<name>/README.md` and `../modules/<name>/<name>.lidl`: per-module cards and contracts.

---

## 0. Direct call, intent, or both

| You need… | Use | Why |
|---|---|---|
| Data or an action from another backend | **Direct call**: list it in `dependencies` and call it through a typed or raw lp client | "A backend that needs another backend should make that call, not raise an intent" ([intents doc §2][int-providers]) |
| The user to decide, approve or see something in another app's UI | An **intent** from your `ui_qml` (`uses`, then `logos.request`) | Only `ui_qml` modules may provide or use intents. A core module cannot ([builder `provides`][cfg-provides]) |
| A signature that a human has to approve (signer manager, Monero send) | **Both**: the backend calls `signer_manager_module.request_approval` (or `tx_sender_module.send`, or the Monero backend's `prepare_send`) directly, and the UI raises the approver's intent with the returned handle | The official wallets split signing into a *requester* (any named module) and an *approver* (one UI). See §5 |

---

## 1. `metadata.json` fields that matter

Field reference: [builder `docs/configuration.md`][cfg]. Parsing: [`lib/parseMetadata.nix`][parse].

| Field | What it does | Gotchas |
|---|---|---|
| `dependencies` | Generates a typed `modules().<name>` wrapper from the dep's published `.lidl`. The dep is auto-loaded before you. If it fails to load, you fail to load ([cfg][cfg-deps]) | Entries are `"name"` or `{name, version?, signer?}`. The flake input passed in `flakeInputs` must be keyed by the **module name**, e.g. `keystore_module = inputs.logos-evm-keystore-module`. Every dep must publish `packages.<sys>.lidl`, or the build refuses it by name ([common.nix][common-deps]) |
| `version` (in a dep entry) | npm-style range, e.g. `"~0.1.0"`. **liblogos refuses to load you** if the installed dep does not satisfy it ([dependency_gate.h][dep-gate]) | Fails closed. Supports `^ ~ x * comparator-sets`. Hyphen ranges and prereleases (`1.0.0-dev` against a caret range) are refused. An unversioned dep is not gated at all |
| `signer` (in a dep entry) | A `did:jwk:` publisher pin. Carried into the manifest, checked by lgpm (`SignerMismatch`/`SignerUnknown`) | **Not enforced at load** ([dependency_gate.h][dep-gate]). The catalog has zero signatures today ([intents doc §6][int-limits]) |
| `optional_dependencies` | Same typed wrapper ([cfg][cfg-optdeps]). Never fails your load. **Loaded with you when it is installed**: both hosts load a module's installed optional deps along with it ([liblogos `LOGOS_LOAD_REQUIRED_AND_OPTIONAL`][ll-loaddeps], measured in [#6][a6]). `logosctl package install` does not install it, but Basecamp's install dialog offers it pre-ticked | This row used to say "never auto-loaded". That was wrong on 0.3.1 as well. See "Optional dependencies at install and load" below. Bound calls: a call to a module that is installed but not loaded waits the caller's full deadline, then fails. Check for `object_unavailable` |
| `interface_dependencies` | Code against a contract shape and bind the provider at runtime (`bind_<iface>(name)`) | Objects only: `{name, file, input?, impl_class?}` |
| `dependency_overrides` | `{ "<dep>": { file, input?, impl_class? } }` forces the contract source, e.g. a vendored `.lidl` ([parse][parse-overrides]) | Satisfies the "must publish a `.lidl`" check. Bundling the dep into a standalone runner still needs its flake input |
| `include` | Extra files staged into the package (licenses, side libraries) from the build's `lib/`. Can be overlaid per platform ([cfg §platforms][cfg-platforms]) | Keep the base `[]` and put per-OS files in `platforms` overlays |
| `capabilities` | **Decorative.** Nothing reads it ([parse][parse-hostsvc]) | The real privilege key is `host_services` (`token_registry`, `token_delivery`). It is restricted to `capability_module` at build time |
| `interface` | `universal` (C++ impl header → derived contract), `cdylib` (your code exports the module-impl C ABI: Rust, Nim), `legacy` (no glue). A core module with `main` + `legacy` is refused ([cfg][cfg-interface]) | Selects which consumer surface you get (next row) |
| `codegen` | `impl_header`/`impl_class` (universal), `lidl` (contract-first cdylib), `rust {crate, trait?, source?}`, `rep` (ui_qml backend), `consumer_api_style` (`lp`/`qt`), `nim {crate, main, staticlib, link}` ([cfg][cfg-codegen], [mkLogosModule nim][mk-nim]) | `codegen.nim.packages` (pinned nimble deps) is **not upstream**. It lives in [logos-module-builder#226][pr226], which is still open |
| `concurrency` / `max_workers` | `"single"` (default, one handler at a time) or `"multi"` (bounded pool) ([cfg][cfg-conc]) | A blocking outbound `lp_invoke` inside a `single` handler stalls every other caller of your module |
| `provides` / `uses` | App-to-app intents, `ui_qml` only (§6) | `uses` entries must be **objects**. `["x"]` parses but declares nothing, so every request fails `not_declared` |

### How a dependency gets installed

1. **Bundle time.** `nix build .#lgx` copies `dependencies` (with `version`/`signer`) into the signed `manifest.json`. The catalog index carries it, e.g. `tx_sender_module` 0.2.0 depends on `signer_manager_module ~0.2.0` (`registry.json`, 2026-11-30); in the 2026-10-01 snapshot [`data/catalog-index.snapshot.json`](../data/catalog-index.snapshot.json) its 0.1.0 depended on `keystore_module ~0.1.0`.
2. **Catalog install (Package Manager UI).** `package_downloader.resolveDependencies` and `downloadResolvedDependencies` resolve the manifest list against the merged catalog. Given the installed list, an installed dep that satisfies the range is kept; otherwise the newest matching version is used ([downloader impl.h][dl-resolve]). Basecamp shows `basecamp.packages.confirm_install` (the "Install Package?" dialog), then installs in dependency order. What Basecamp 0.3.2 adds to this:
   - **Optional packages are offered, pre-ticked.** The dialog lists the subject's optional dependencies, transitively. An available one is ticked by default on a fresh install, and an unavailable one is unticked and disabled ([#452][bc-452], [#453][bc-453], [OptionalDependencyPreview.h][bc-optsel]). The 0.3.1 release branch already carried #452 and #453; this guide missed them. New in 0.3.2: an installed optional that no catalog lists shows as installed, not unavailable ([#455][bc-455]). So a default Basecamp install **does** install optional dependencies. Installing `monero_wallet_backend` this way took 4 packages, `monerod_module` included ([#6][a6]).
   - **A dependency only Basecamp ships.** The App Manager dialog resolves against the catalog alone, then skips what is already on disk. A dependency that no enabled catalog lists used to fail that resolve (`no candidate matches`) even when it was installed and in range. It now falls back to the installed copy ([#472][bc-472]). The install gate (an install another app asks for) already resolved against the full installed list.
   - **`package_downloader` must be started.** It does nothing on load, and every method except `start()` answers "not started" until a consumer calls `start()` ([downloader impl.h][dl-start]). Basecamp starts it as soon as it loads, and again before each operation ([#469][bc-469], [#474][bc-474]). A module that calls `package_downloader` itself should call `start()` first; it is idempotent.
3. **Local `.lgx` install (PMUI file picker).** This still installs **only that file** at 0.3.2. Dependencies are not resolved ([PMUI performInstall][pmui-local]). Install the deps first, from the catalog or from local files.
4. **Load.** liblogos loads the deps first and applies the protocol-major gate and the version-range gate ([module_manager.cpp][ll-gate]). A missing dep surfaces as Basecamp's "Missing Dependencies" dialog. Since 0.3.2 the newest version wins: when Basecamp's bundle carries a newer version of a module than the user's copy, the bundled one loads, and installing a version older than the bundled one succeeds but has no effect ([#479][bc-479]).
5. **Variants.** The catalog publishes only portable variants: `darwin-arm64`, `linux-amd64`, `linux-arm64`, and `windows-x86_64` for most packages. See [`compatibility.md` §4](compatibility.md#4-variants-portable-vs-dev).

**Nothing loads a core module after it is installed** ([#6][a6]). Not the install, not a Basecamp restart, and not a call to it. Basecamp loads core modules when a `ui_qml` app that depends on them opens. The Modules tab also has a manual load. [`../stacks/platform.md`](../stacks/platform.md) covers the lifecycle.

### Optional dependencies at install and load

Measured on Basecamp 0.3.2 and logosctl 0.3.0 ([#6][a6]). The source agrees, and it was the same at 0.3.1.

| Step | What happens to an optional dependency |
|---|---|
| `logosctl package install` | Not installed |
| Basecamp "Install Package?" | Offered, and ticked by default when available (above) |
| Load, logosctl | Loaded if installed, transitively. `module load monero_wallet_backend` printed "Dependencies loaded: monero_wallet_core_module, monero_node_module, monerod_module". `monerod_module` is an optional dependency of `monero_node_module` |
| Load, Basecamp | `CoreModuleManager::loadModule` uses `LoadPolicy::RequiredAndOptional` ([CoreModuleManager.cpp][bc-loadpolicy]). Opening a `ui_qml` app runs `PluginLoader::loadCoreDependencies`: required dependencies, then the installed optional ones ([PluginLoader.cpp][bc-coredeps]) |
| Load fails or dep is absent | Logged and skipped. Your load still succeeds. An optional dep is admitted only if all of its own required deps are installed ([liblogos `LogosLoadDeps`][ll-loaddeps]) |

### When the callee is not loaded

Measured on Basecamp 0.3.2 ([#6][a6]):

- **A module-to-module lp call** to a module that is installed but not loaded blocks for the **caller's** timeout, then fails with `object_unavailable`. At the default it took 19.97 s. Under a 1.5 s budget it took 1.47 s. Pass a short timeout on any call to a dependency that may not be up.
- **`logosctl call`** instead fails fast with `MODULE_NOT_LOADED` (0.04 s), because the daemon checks first. CLI timing does not predict module-to-module timing.
- **`lp_get_methods` takes no deadline.** In a standalone runner it blocked about 20 s on a module the host did not have.
- **Unverified:** logos-protocol [`0ec3cbe`][lp-absent] makes a QtRO acquire for a module that nothing listens for give up after a 1 s grace instead of the full budget. Each module embeds the protocol its builder pinned, and builder 0.3.3 pins one that carries this fix (`9d59f5de`). [#6][a6] does not record which protocol the measuring caller embedded. Whether a caller built with builder 0.3.3 fails in about 1 s was not measured.

> **Pin a range on anything you call through raw lp.** An unversioned dep resolves to the newest catalog version. On 2026-11-04 that was `delivery_module 0.4.0`, `lez_core 0.5.1` and `blockchain_module 0.3.4`, and nothing type-checks a raw `lp_invoke` against the new contract. delivery `0.3.0` added a `source` field before `timestamp` in `messageReceived` ([muster delivery.nim][m-deliv-hdr]). It was still there at `0.4.0`, and `0.4.0` itself only added methods (`getLocalMixPeerRecord`, `addMixPeer`). On 2026-11-30 the index no longer lists `delivery_module 0.4.0` at all: its newest is `0.3.3`, whose vendored contract still has `source` ([`delivery_module.lidl`](../modules/delivery_module/delivery_module.lidl)), and `blockchain_module` is at `0.4.0` (not re-read for breaking changes here). So "newest" can also move backwards. A range does not protect you from a breaking patch release, and two have shipped:
>
> - `lez_core 0.5.1` dropped `statistics_path` from `create_new` and `open`, and removed `token_elf`, `amm_elf` and `ata_elf`, so `~0.5.0` admits it (`git diff 335c097 HEAD -- modules/lez_core/`).
> - `blockchain_module 0.3.4` (the catalog has no `0.3.3`) removed `update_user_config`, `migrate_user_config`, `migrate_user_config_0_1_2` and `merge_user_config`, dropped `keystore_path` from `participate`, and dropped `user_config_path` from `generate_key`, `add_key` and `remove_key`. So `~0.3.0` and `^0.3.2` both admit it (`git diff 85f999a -- modules/blockchain_module/blockchain_module.lidl`). Its own UI shows the limit of a loose range: `blockchain_ui 0.3.0`–`0.3.2` declared `>=0.3.0`, which `0.3.4` satisfies, and `0.3.5` dropped the range altogether.
>
> **An exact pin is the other edge.** Five catalog packages declare `lez_core` exactly `"0.4.3"`: `amm_module`, `amm_ui`, `token_module`, `token_ui` and `oracle_module`. That is the legacy LEZ v0.2.x line (lez-programs' `flake.nix` at [`543563a`][lp-pin] calls it "LEZ v0.2.4 legacy wallet-ffi"). `lez_wallet_ui` declares `>=0.5.1`, and the catalog offers `lez_core` `0.4.0` to `0.5.1`. Rule 7 of [`compatibility.md`](compatibility.md#0-the-rules-in-the-order-they-bite) applies as written: the gate compares each dependency's range with the **one** installed `lez_core`, so by that rule no single `lez_core` satisfies both groups and they cannot be co-installed ([dependency_gate.h][dep-gate]). That follows from reading the gate and the manifests. Nothing was installed or loaded to confirm it, so the runtime behaviour is **unverified**. So is how liblogos reads a bare `0.4.3`: the gate's header lists `^ ~ x * comparator-sets` and does not name an exact version. If you depend on `lez_core` yourself, pick the line you want and pin to it, because an unversioned dep lands on `0.5.1` and cannot sit beside the DEX, token or oracle modules.

---

## 2. Getting a dependency's contract (`.lidl`)

A `.lidl` file is the language-neutral module contract. It declares the module name, version, `depends`, `method`s and `event`s. Its type vocabulary is `tstr`, `bstr`, `int`, `uint`, `bool`, `[T]`, `{tstr: T}`, `any`, `result` and `?T`. Each SDK has a codegen backend over the shared frontend ([logos-lidl][lidl-readme]), so a consumer generates typed callers **without building the dependency**.

```bash
# Every builder-made module flake exposes packages.<system>.lidl
nix build 'github:logos-co/logos-signer-manager-module/152c96d185f4b31d11485e5b0dca4b6266615e57#lidl'
cat result/signer_manager_module.lidl    # → 46 methods, 10 events
```

The counts are those of this repo's copy, built from that pin ([`signer_manager_module.lidl`](../modules/signer_manager_module/signer_manager_module.lidl)); the command itself was last run on 2026-10-01, against keystore_module (36 methods, 3 events then; 68 and 6 at `de0b8a1`).

- **Where it comes from** ([mkLogosModule][mk-lidl]):
  - `universal` modules: derived from the impl header (`logos-cpp-generator --header-to-lidl`).
  - contract-first `cdylib` modules: the committed `codegen.lidl`, normalised.
  - rust-first modules: derived from the trait.
  - Current bundlers also ship it as a root asset of the `.lgx`: `lgx extract X.lgx --assets-only` gives `assets/lidl/<name>.lidl` ([lgx README][lgx-readme]). Muster's July-generation `.lgx` (manifest `0.3.0`) carries no assets (checked).
- **This repo vendors them** at `modules/<name>/<name>.lidl`, built from each module's pin in `registry.json` (`.modules[].source.commit`, stamped in `modules/<name>/.contract-commit`). [`data/catalog-pins.tsv`](../data/catalog-pins.tsv) is the 2026-10-01 snapshot, not the current pins. Use these to read a contract, or as a `dependency_overrides.file`.
- **Inspect a built plugin.** `nix build github:logos-co/logos-module#lm`, then `lm methods <plugin.so> --json` or `lm metadata <plugin.so> --json` ([logos-module README][lm]).
- **Parser skew.** Your builder parses every dep's `.lidl`, even deps you only call raw. `optional_depends` entered logos-lidl on 2026-09-07 ([c0d9f9c][lidl-optdeps]). An older builder cannot read a contract that uses it, so Muster strips the line with `sed` ([muster module/flake.nix][m-flake-sed]). The keystore, monero-core, monero-backend and tx_sender contracts of 2026-10-01 parsed with the June frontend (`logos-lidl@8c95d4f`) that Muster's builder resolves. This was checked on 2026-10-01 by running the Nim generator linked against that build. The 2026-11-28 contracts were **not** re-run: the keystore's grew to 68 methods, the Monero backend's to 35, and `signer_manager_module`'s is new. None of the five vendored copies carries an `optional_depends` line (checked 2026-11-30; `signer_manager_module` prints `depends []` although its `metadata.json` lists optional dependencies), so the known skew does not apply, but parsing them with the June frontend is **unverified**.

---

## 3. Calling a dependency, per language

### C++ — `interface: "universal"` (logos-cpp-sdk)

Write a plain impl class deriving `LogosModuleContext`. The builder emits `logos_sdk.h` with a `LogosModules` aggregate that has one member per dependency ([cpp-sdk README][cpp-universal]). A universal core module gets the Qt-free `lp` surface: `std::string`, `int64_t`, `LogosMap`.

```cpp
// metadata.json: "interface":"universal", "dependencies":[{"name":"signer_manager_module","version":"~0.2.0"}]
logos::CallError err;
std::string r = modules().signer_manager_module.request_approval(intentJson, &err, /*timeout_ms=*/5000);
if (!err.code.empty()) { /* err.code: object_unavailable | dispatch_failed | invalid_args | unknown_method … */ }

modules().signer_manager_module.request_approvalAsyncResult(intentJson,
    [](logos::AsyncResult<std::string> r) { if (r.ok()) use(r.value); });
```

- There are three entry points per method: `foo(…, CallError* = nullptr, timeout)`, `fooAsync(…, cb)` and `fooAsyncResult(…, cb)` ([README][cpp-surfaces]). Prefer `AsyncResult`, because `fooAsync` cannot tell a failure from a legitimate zero value.
- **`unknown_method` is now real.** A provider refuses a call by returning `{code, message, origin}` as its result, and the generated wrappers fold the closed set `dispatch_failed`, `invalid_args` and `unknown_method` into `CallError` ([generator_lib.cpp][cpp-reject]). Until the 0.3.2 relock no provider emitted `unknown_method`. A call to a method the target lacks returned a bare null, which a typed caller read as the return type's default with an ok `CallError`. Providers built on cpp-sdk `3bf5365c`, rust-sdk `040e94e8` or the matching plugin-qt now refuse an unknown name ([Basecamp #462][bc-462], [logos_module_impl.h][abi-dispatch]). A provider built on an older builder still answers null. Basecamp 0.3.2's bundled capability_module, package_manager and storage_module are among these ([#462][bc-462]).
- **Untyped escape hatch:** `modules().dynamic("x")` returns `logos::LpClient`. Use `nlohmann::json invoke(method, args, CallError*, int timeout_ms)` ([logos_lp_client.h][cpp-lpclient]).
- **Who called you:** `logos::currentCaller()` returns a `LogosCaller` with `isHost()` and `isModule(name)` ([logos_caller.h][cpp-caller]).
- The snake_case wrapper names (`request_approvalAsyncResult`) follow the README's `fooAsyncResult` rule. Not compiled here, so **unverified** for snake_case contracts.

### Rust — `interface: "cdylib"` + `codegen.rust` (logos-rust-sdk)

The builder supplies the SDK crate, runs `logos-lidl-gen` and emits `generated/provider_gen.rs`. There is no `build.rs` ([rust-sdk README][rs-modules]).

```rust
// The official tx_sender does exactly this (glue.rs L1247-1250 at f1754c3b):
let raw = modules().signer_manager_module
    .request_approval_with_timeout(&intent.to_string(), t)?;   // Result<String, LogosError>
modules().signer_manager_module.request_approval_async(&intent, |res| { /* Result<String, _> */ });
```

tx_sender's own line maps the error before `?` ([glue.rs][txs-approve]); the `_async` line is the README's pattern, not tx_sender's.

- The twins are `_async`, `_with_timeout` and `_async_with_timeout`, with a 20 s default deadline ([README][rs-modules]).
- A provider's refusal reaches you as `Err(LogosError::PluginCallFailed)` ([plugin.rs][rs-fold]). The SDK's closed set is `dispatch_failed`, `invalid_args` and `unknown_method`, and a Rust provider now answers an unknown name with `unknown_method` ([args.rs][rs-reject]). The caveat about older providers in the C++ section applies here too.
- To depend on a module whose contract you hold as a file, use `dependency_overrides: {"signer_manager_module": {"file": "contracts/signer_manager_module.lidl"}}`. Pass the flake input as well if a standalone runner must bundle it.
- **Origin is automatic.** The scaffold bakes `LOGOS_MODULE_NAME` from the contract ([README "announced origin"][rs-origin]). Before that fix the Rust SDK announced `"core"`, which made a module look like the host anchor.
- **Who called you:** `logos_rust_sdk::current_caller()` returns `Unknown | HostAnchor | Module{name, instance} | Derived | Operator` ([README][rs-caller]).

### Nim — `codegen.nim` + corpetty/logos-nim-sdk

Status: builder `0.3.x` builds `codegen.nim` with the Nim **stdlib only** ([mkLogosModule nim][mk-nim]). Third-party Nim packages, including the SDK itself, need the `codegen.nim.packages` hook from [PR #226][pr226]. Muster pins a fork that carries it.

| SDK piece | What you use it for |
|---|---|
| `logos_sdk/ffi` | Raw `lp_*` bindings: `lp_client_create(target, origin, nil, nil)`, `lp_invoke`, `lp_invoke_async`, `lp_subscribe`, `lp_token_save` ([ffi.nim][nim-ffi]) |
| `logos_sdk/plugin` | `newPluginProxy(target, origin = "core")` with `callSync`, `callAsync`, `subscribe` and `methodsOf` ([plugin.nim][nim-plugin]) |
| `logos_sdk/api` | `saveToken`, `context()`, `emit` |
| `logos_sdk/bytes` | The `{"_bytes":"<b64url>"}` codec, shared with the Rust SDK |
| `lidl-gen` | `provider` (your module's export surface), `client` (typed wrapper per dependency), `driver` (Muster manifests) |

Generate a typed client the way Muster's `tools/regen.sh` does:

```bash
lidl=$(nix build --no-link --print-out-paths github:logos-co/logos-lidl#logos-lidl)
git clone https://github.com/corpetty/logos-nim-sdk && git -C logos-nim-sdk checkout 6077eb70a8709dccf3d60601121dbf66e794b89c
nim c -d:LIDL_INC:$lidl/include/lidl -d:LIDL_C_A:$lidl/lib/liblogos_lidl_c.a -d:LIDL_A:$lidl/lib/liblogos_lidl.a \
      --out:lidl-gen logos-nim-sdk/lidl-gen/lidl_gen.nim
./lidl-gen client signer_manager_module.lidl nim-lib/signer_manager_client.nim signer_manager_module
```

```nim
let sm = newSignerManagerClient(origin = "muster_module")   # NEVER rely on the default
let reply = sm.request_approvalOrRaise($intent)             # raising twin; request_approval() is lenient ("" on failure)
```

The type name follows the generator's rule (`signer_manager_module` → stem `signerManager` → `SignerManagerClient`, [gen.nim][nim-gen-client]); this client was not generated here.

**Verified 2026-10-01** with `nim check` against the SDK at `6077eb7`, on the contracts of that day. The SDK has not moved since. The contracts have: on 2026-11-28 keystore_module went to 68 methods, tx_sender_module stayed at 9, monero_wallet_backend went to 35 (three `tstr` methods added), monero_wallet_core_module stayed at 19, and signer_manager_module (46 methods) is new. None of this was re-run, so treat the table as the 2026-10-01 result:

| Contract (2026-10-01) | Result |
|---|---|
| `keystore_module` | Generated 36 methods and compiled |
| `tx_sender_module` | Generated 9 methods and compiled |
| `monero_wallet_backend` | Generated 32 methods and compiled |
| `monero_wallet_core_module` | Generated 19 methods but **did not compile**. The parameter `addr` (in `addressValid`) is a Nim keyword, and the generator does not escape it ([gen.nim][nim-gen-client]). Rename it by hand or patch the generator. Still there at 0.2.0 |
| `signer_manager_module` | Not run. Its parameter names (`config_json`, `intent_json`, `handle`, `receipt`, `bundle_id`, `signer`, `password`, `params_json`, `group`) include no Nim keyword, but whether it compiles is **unverified** |

Gaps to know about:

- **The default origin is `"core"`** in both `newPluginProxy` and every generated `new<X>Client` ([plugin.nim][nim-plugin], [gen.nim][nim-gen-client]). The Rust SDK had the same default before its fix, and its README says such a module "authorizes as the host at every callee" ([rust-sdk README][rs-origin]). The signer manager, the keystore and the monero backend refuse the host anchor (§5). Always pass `origin = "<your module name>"`. What the 0.3.2 runtime does with a Nim module's `"core"` origin was not tested here.
- The generated client has **no typed events and no async wrappers**. Use `proxy.subscribe` and `callAsync`, or the raw `lp_*` calls.
- The provider surface exports only the protocol-0.2 module-impl ABI (7 symbols) and hard-codes `logos_module_get_protocol_version` to `"0.1.0"` ([gen.nim][nim-gen-provider]). This is the root of the Nim SDK skew in [`compatibility.md` §2](compatibility.md#2-the-unload-callback-crash-what-actually-happened).
- There is no `current_caller()` in Nim, because `logos_module_set_call_caller` is not exported. A Nim provider cannot tell who is calling it.

### QML UI plugins (`ui_qml`)

| Shape | Call | Notes |
|---|---|---|
| QML only | `logos.callModuleAsync("keystore_module", "list_accounts", [], function(json) {...}, 30000)` | Holds the call until the module appears, and the deadline also bounds that wait. The callback receives a JSON **string**. `logos.callModule(...)` is the synchronous form: avoid it at startup ([LogosQmlBridge.h][qml-call]). Since 0.3.2 a provider's refusal comes back as the bridge's error payload, not as a value: "Method not found" for `unknown_method`, "Call refused" for `invalid_args`/`dispatch_failed` ([LogosQmlBridge.cpp][qml-refusal]) |
| C++ backend (`interface: "universal"` + `codegen.rep`) | `modules().keystore_module.list_accounts()` | Qt-typed (`QString`, `qlonglong`). The dep must be in **the UI's** `dependencies` and flake inputs. Muster's backend does this for `muster_module` ([muster_ui_backend.cpp][m-ui-backend]) |

A view's bridge calls out "as an ADMITTED consumer, not as its host", under the view's own identity ([LogosQmlBridge.h][qml-consumer]). This is why `evm_signer_ui` can hold the signer manager's approver role by name (and still holds the keystore's, by default).

---

## 4. Events

| Language | Subscribe | Delivery thread / caveats |
|---|---|---|
| C++ | `modules().dep.onEventName([](const std::string& a, int64_t b) {...})`. Raw form: `LpClient::subscribe(event, cb)` returns an `LpSubscription` ([README][cpp-events], [lp_client.h][cpp-lpsub]) | At protocol 0.9, `onSubscriptionStatus` reports `Lost`, then `Armed` with a higher generation. That means the provider restarted, and the events in between are gone |
| Rust | `let sub = modules().dep.on_event()?;` then `for ev in sub { DepClient::decode_event(&ev) }` in a spawned thread ([README][rs-events]) | The subscription owns its client share. It unsubscribes when dropped |
| Nim | `proxy.subscribe("approval_settled", cb, userData)` with `cb: proc(eventName, dataJson: cstring, userData: pointer) {.cdecl, gcsafe.}` | `cb` runs on a foreign thread. Do no Nim GC work there: copy `dataJson` into a queue and drain it on the module thread. `GC_ref` the object behind `userData`. This is Muster's `inbound_queue` pattern ([delivery.nim][m-deliv-cb]). The payload is a JSON array |
| QML | `logos.onModuleEvent("keystore_module", "accounts_changed")`, then `Connections { target: logos; function onModuleEventReceived(module, event, data) {...} }` ([LogosQmlBridge.h][qml-events]) | Accepted is not the same as live. `logos.pendingEventSubscriptions()` lists the ones not yet armed |

The event plane carries **no auth token**, so payloads must not hold secrets. The signer manager's `approval_offered`, `approval_progress` and `approval_settled` carry the handle (and a state) only ([specs §Events][sm-events]). It announces `approved`, `rejected` and `cancelled`, but an offer nobody claimed in 60 s settles `expired_no_ack` **silently** (from reading [glue.rs][sm-cancel-emit] and [approval.rs][sm-sweep]). The keystore's own queue announced neither `expired_no_ack` nor `cancelled` ([keystore specs §Events][ks-events]). Always back an event with polling `approval_status`.

---

## 5. Caller identity, `capability_module`, and permissions

### How a call gets attributed (Basecamp 0.3.2)

1. **Anchor token.** The host loads your module and seeds its own token through `logos_module_accept_token`. In Nim this is `saveToken` → `lp_token_save`. If you drop this step, every outbound call is rejected ([nim-sdk CLAUDE.md][nim-claude]).
2. **First call to a target.** Your lp client asks `capability_module.requestModule(fromModuleName, target)`. capability_module then works through these checks ([impl.cpp][cap-impl]):
   - It takes **your name from the platform's caller document** (`logos::currentCaller()`), **not** from `fromModuleName`. That argument is dead ABI and only triggers a warning.
   - It refuses an unnamed caller.
   - It checks that the target is loaded.
   - It applies the access policy.
   - It mints a token and pushes it **to the target**, filed under your name (`informModuleTokenTo(…, moduleName=callerName, …)`).
3. **The call.** The target's generated glue resolves the token you present to your name. It pushes `{"kind":"module","name":"<you>"}` through `logos_module_set_call_caller` (protocol ≥ 0.6) for the duration of that dispatch ([logos_module_impl.h][abi-caller]). The handler reads this with `currentCaller()` or `current_caller()`.

The `caller_json` arms are `unknown`, `host`, `module{name, instance?}`, `derived{parent, leaf}` and `operator{name}`. An unrecognised arm reads as `unknown`. The ABI itself says "Nothing here is spelled 'verified'". A module name is **token-bound**, and the name is self-declared in unsigned metadata.

**Access policy.** Basecamp 0.3.2 installs **none** by default, so enforcement is off. `--access-policy enforce` (or `LOGOS_ACCESS_POLICY=enforce`) is deny-by-default: a module may only call the modules it declares as dependencies ([main.cpp][bc-policy]). capability_module's own gate is still fail-open for a target with no registered restriction. Declare every module you call in `dependencies`, or your module breaks under `enforce`. `optional_dependencies` count as declared: under `enforce`, liblogos allows each target's loaded direct dependents to call it, optional dependents included ([module_manager.cpp][ll-derived]). That was read from the source and not exercised here. Since 0.3.2 liblogos registers a module's token before the module holds it, and counts a dependent that is still loading. Before that, a call a module made from its own init could be refused until a token re-exchange won a race ([liblogos 7d372f5][ll-inflight]).

### What the official wallet modules do with the caller

| Module | Gate | What a third-party module (e.g. `muster_module`) can do |
|---|---|---|
| `signer_manager_module` (new 2026-11-28; holds no keys; [specs §roles][sm-tiers]) | **A** (approver, default `evm_signer_ui`): `pending`/`acknowledge`/`choose_signer`/`approval_signers`/`approve`/`reject`, plus the Signer app's wallet settings. **B** (any *named* module): `request_approval`/`approval_status`/`fetch_result`/`ack_result`/`cancel_approval` (all but the first need the receipt), `roster`, `request_open`, `request_unlock`, `wallets`, `data_key` (your own keys only). **C** (anyone): `accounts`, `signers`, `caller_identity`, `configure`. **D** (custodian, default `evm_keystore_ui`): `open_accounts`, `unlock`, `lock` | Read accounts (`accounts`, `roster`; no xpubs). **Request** signatures (B) with the keystore's intent format and limits: at most 4 pending per requester, 16 in total, 64 KiB per intent ([specs §intent][sm-intent]). The manager renders the request, computes every digest, has the account's signer (keystore, Keycard, Keycard Shell) sign, and checks each signature before you can collect it ([specs §flow][sm-flow]). It can **never** approve, sign silently outside an unlock the person granted, or create keys |
| `keystore_module` ([specs §tiers][ks-tiers]) | **A** (approver, default `evm_signer_ui`): `pending`/`acknowledge`/`approve`/`reject`. **B** (any *named* module): `request_approval`/`approval_status`/`fetch_result`/`ack_result`/`cancel_approval`. **C** (ungated): reads, `caller_identity`, `configure`. **D** (custodian, default `evm_keystore_ui`): every account mutation. **M** (manager, default `signer_manager_module`): the signer interface's `sign`, `unlock`, … ([specs §signer][ks-signer]) | Read accounts (C). Its own Tier B approval queue is still in the contract "until its last caller has moved to the manager", but `evm_signer_ui` 0.2.1 calls only `signer_manager_module`, so a request made here is never shown and expires after 60 s (from reading evm_signer_ui's source; not run). **Request signatures through the signer manager instead.** It can **never** approve, sign silently, or create keys |
| `tx_sender_module` | Records the attested caller on every row and appends it to the human-facing claim line: "the module that asked as the runtime attested it" ([glue.rs][txs-send], [caller_name][txs-caller]) | `send(request_json)` reserves nonces and asks **the signer manager** for **one** approval. It returns `{ok, pending:true, requestId, handle}` (the signer manager's handle) and **never a hash**; `code:"locked"` while the account's wallet is locked. Poll `send_status`: "this call IS the broadcast" |
| `monero_wallet_backend` | custodian/approver default `monero_wallet_ui`. `prepare_send` and `cancel_send` are open to any **named** module. `confirm_send` is approver-only. The host anchor is refused ([gate.rs][xmrb-gate]). Unchanged at 0.2.0 except that the custodian also holds `set_tor_use` and `set_local_sends` | `prepare_send({address, amountXmr\|amount, priority?, accountIndex?})` returns a `requestId`, or `{ok:false, code:"waiting_for_tor"}` until the wallet has moved onto Tor. Poll `send_status` until `previewed`. A human confirms. At most one send is in flight ([glue.rs][xmrb-send]) |
| `monero_wallet_core_module` | **None**, still at 0.2.0. The source at the pin has no caller check ([wallet_runtime.cpp startJob][xmrc-jobs]) | Anything, including `startJob("create_transaction")` (no password) and `startJob("commit_transaction")` on whatever wallet is open. It is **one engine with one open wallet** ("a wallet is already open; close it first", [wallet_runtime.cpp][xmrc-one]). See the warning in §7.3 |

**What this means for a module that requests signatures.**

- Your module name is what the human sees on the signer manager's `acknowledge` (`requester`) and in tx_sender's claim line. Your `purpose` text is shown as *your claim*, never as fact.
- **Announce your real name.** `"core"` and `"capability_module"` are role labels for the host anchor. A module that announces one of them "authorizes as the host at every callee" ([rust-sdk README][rs-origin]). The signer manager, the keystore and the monero backend refuse the host anchor at their request tiers.
- **Do not call `configure`** on the signer manager or the keystore. Both are ungated but *total*: the signer manager's `{approvers?, custodians?, signers?}` replaces all three lists, so naming yourself anything strips `evm_signer_ui`, `evm_keystore_ui` and the default signers (`keystore_module`, `keycard_shell_module`, `keycard_module`) unless you restate them ([specs §configure][sm-configure]). It is a documented, deliberate exposure, not an API.
- **The `receipt` is returned exactly once.** It alone authorises `fetch_result`, so persist it with the request.
- **Unlocked wallets.** Signers list a wallet's accounts only while it is unlocked (once per session, in the Signer app), and a request no holder can take is refused at `request_approval` ([specs §wallets][sm-wallets], [§flow][sm-flow]). So expect a refusal while the wallet is locked, and have your UI raise `wallets.unlock` (§6) first. The exact error for that case is **unverified**.
- **Check attribution first.** Call `signer_manager_module.caller_identity()` and expect `{"ok":true,"kind":"module","identity":"<your name>",…}` (it also lists `approvers`, `custodians` and `signers`). If you see `host` or `unknown`, your origin or token plumbing is wrong ([keystore specs §caller identity][ks-caller] measured the same field shape for the keystore).

---

## 6. App-to-app intents (handing the user to another app)

Sources: [`docs/app-to-app-intents.md` @ 0.3.2][int] (unchanged since 0.3.1) and the Basecamp `CLAUDE.md` "App-to-app intents" section.

```json
"uses": [ { "intent": "evm.signing.approve" } ]
```

```qml
logos.request("evm.signing.approve", { handle: h }, function (res) {
    // res = { ok, data, error } — always all three keys, fires exactly once, always async
    // error ∈ not_declared | unavailable | bad_request | cancelled | timeout | failed
})
```

- **Routing:**
  - A request names a capability, never a provider.
  - The user confirms every cross-app dispatch.
  - The broker mints a separate dispatch id, so a provider cannot forge or enumerate requests.
- **No enumeration:** `unavailable` deliberately merges "nothing installed" with "denied", on a 400 ms floor.
- **Deadlines:**
  - A dispatch that no handler accepts times out at 20 s.
  - An accepted one has a **10-minute backstop**. Answer when the work has *started*, not when a chain confirms it.
- **Navigation:** when the provider answers, the shell returns the user to the requester. `"handoff": true` on the provider side opts out of that.
- **Params:** the provider's `params` are enforced just before dispatch (`bad_request`). Extra fields pass through.
- **Not signed.** A name is a claim, and the provider renders what is signed ([§6 limits][int-limits]).

**Wallet intents in the catalog** (from each pinned `metadata.json`, via `registry.json` on 2026-11-30; the 2026-11-28 wallet releases added `wallets.unlock`, `keystore.accounts.open`, `tor.manage`, the Zcash and Bitcoin intents, and a second `evm.accounts.manage` provider):

| Intent | Provider | Params | Handoff | Used today by |
|---|---|---|---|---|
| `evm.signing.approve` | `evm_signer_ui` | `handle` (the **signer manager's** approval handle; a keystore handle is not shown) | no | `eth_wallet_ui`, `uniswap_ui`, `bitcoin_wallet_ui` |
| `wallets.unlock` | `evm_signer_ui` | `seeds?` (signer manager seed ids, or with `signer` that signer's own names), `signer?`, `openHandle?` (an open the app asked the signer manager for) | no | `eth_wallet_ui`, `uniswap_ui`, `bitcoin_wallet_ui`, `evm_keystore_ui`, `keycard_ui` |
| `evm.transactions.send` | `eth_wallet_ui` | `calls[{to, value?, data?, gasLimit?, label?, meta?}]`, `purpose`, `chainId?`, `from?`, `tier?` | no | — |
| `evm.accounts.manage` | `evm_keystore_ui` **and** `keycard_ui` (two providers, so the user picks) | — | yes | `eth_wallet_ui`, `uniswap_ui`, `bitcoin_wallet_ui` |
| `keystore.accounts.open` | `evm_keystore_ui` | `handle` (the signer manager's open or unlock request) | no | — |
| `monero.wallet.unlock` / `zcash.wallet.unlock` | `monero_wallet_ui` / `zcash_wallet_ui` | `wallet` | no | — |
| `monero.accounts.manage` / `zcash.accounts.manage` | `monero_wallet_ui` / `zcash_wallet_ui` | — | yes | — |
| `tor.manage` | `tor_ui` | — | yes | `monero_wallet_ui`, `zcash_wallet_ui`, `bitcoin_wallet_ui` |
| `monero.node.configure` / `bitcoin.node.configure` / `zcash.node.configure` / `evm.rpc.configure` / `evm.token_lists.configure` / `evm.verified_routing.operate` | `monerod_ui` / `bitcoind_ui` / `zebrad_ui` / `eth_rpc_ui` / `token_list_ui` / `verified_proxy_ui` | `network?` / `network?` / `network?` / — / — / — | yes | wallet UIs (and `eth_rpc_ui` for verified routing) |

The copyable pattern is **backend requests, UI escorts**: the backend calls `signer_manager_module.request_approval` (or `tx_sender.send`), receives a `handle`, and the UI raises `evm.signing.approve {handle}`. If the user ignores the escort, `evm_signer_ui` still lists the request through the signer manager's `pending` and `approval_offered`. If the account's wallet is locked, raise `wallets.unlock` first.

---

## 7. Worked example: Muster

Muster is `corpetty/muster`. It has a Nim core module (`module/`) and a QML UI (`ui/`). The citations below are for `origin/main` [`fff01af`][m] (2026-10-01).

### 7.1 How Muster calls `lez_core` and `delivery_module` today

| File | What it does |
|---|---|
| [`module/metadata.json`][m-meta] | `type: core`, `interface: cdylib`, `codegen.lidl: src/api/muster.lidl`, `codegen.nim {crate: nim-lib, main: muster_module.nim, staticlib, link: [sodium], packages: [logos-nim-sdk@6077eb7, nim-eth, nim-web3, …]}`. `dependencies: ["delivery_module", "lez_core"]`, **unversioned** |
| [`module/flake.nix`][m-flake] | Builder is the fork `corpetty/logos-module-builder@c10a94c`, with every SDK input overridden to the protocol-**0.2.0** generation (`cpp-sdk c3fa1b5a`, `protocol 6401e30a`, …). `flakeInputs = { delivery_module = …; lez_core = inputs.lez_core; } // inputs` maps flake inputs to module names. `deliveryForModule` strips `optional_depends` from delivery v0.3.0's `.lidl` |
| [`nim-lib/muster_gen.nim`][m-gen] | Provider surface generated by `lidl-gen provider` (`tools/regen.sh`): the 7 `logos_module_*` exports. `accept_token` calls `saveToken` |
| [`src/transport/delivery.nim`][m-deliv] | `lp_client_create("delivery_module", "muster_module", nil, nil)` with an explicit origin. It runs `createNode` and `start` synchronously via `lp_invoke`, then `lp_subscribe("messageReceived", cb, self)`. The callback copies into an `InboundQueue`, and `poll()` drains it on the module thread. `send` and `storeQuery` use `lp_invoke_async` |
| [`src/wallet/lez_lp.nim`][m-lez] | `lp_client_create("lez_core", origin, …)`. `rawCall` wraps `lp_invoke` with a 15 s read budget. Proving transfers use `lp_invoke_async` with a 900 s budget, and the result lands in a queue that a pump drains. It is gated behind `MUSTER_LEZ_REAL` |
| [`ui/metadata.json`][m-uimeta] | `ui_qml` + `universal` + `codegen.rep`. Deps: `muster_module`, `delivery_module`, `lez_core`, the RLN modules. `provides: coordinate.request`. `uses: []` |
| [`ui/src/muster_ui_backend.cpp`][m-ui-backend] | `modules().muster_module.health()` / `.describe()` / `.propose(…)`: Qt-typed generated client |

The pattern: Muster calls its dependencies with **untyped JSON over raw `lp_*`**. It passes an explicit origin, never touches the Nim GC on foreign threads, and pumps long work from the intents tick. Nothing checks those JSON calls against the dependency's contract. That is why the delivery v0.3 move needed hand-written parsers for both event shapes (`received.nim`).

### 7.2 Sketch: adding EVM signatures (`signer_manager_module`)

These steps edit files in the Muster repo. Do them there, not here. Until 2026-11-28 this sketch called `keystore_module` directly. Since the 0.2.x wallet release the keystore is one *signer* behind the keyless `signer_manager_module`, which takes the same `request_approval` calls with the same names, shapes and intent format ("a requester … changes only the module it calls", [README][sm-readme]), and `evm_signer_ui` approves only the manager's requests.

1. **`module/metadata.json`**: add `{"name":"signer_manager_module","version":"~0.2.0"}` to `dependencies`. It pulls `keystore_module ~0.2.0`, and loads `keycard_module` / `keycard_shell_module` when they are installed (its optional dependencies). You no longer need `keystore_module` yourself: `accounts` and `roster` list every signer's accounts. At the same time, pin ranges on the existing deps.
2. **`module/flake.nix`**:
   - Add `logos-signer-manager-module.url = "github:logos-co/logos-signer-manager-module/152c96d185f4b31d11485e5b0dca4b6266615e57";`.
   - Add `signer_manager_module = inputs.logos-signer-manager-module;` to `flakeInputs`.
   - Whether its `.lidl` parses with Muster's builder frontend is **unverified** (§2; it has no `optional_depends` line).
3. **`ui/flake.nix` and `ui/metadata.json`**: add `signer_manager_module`, `keystore_module` **and `evm_signer_ui`** (`logos-co/logos-evm-signer-ui@4b4b196`, 0.2.1) so the standalone runner contains an approver and a signer. Without `evm_signer_ui`, `request_approval` never settles. Add `"uses": [{"intent":"evm.signing.approve"}, {"intent":"wallets.unlock"}]`.
4. **Client**: pick one.
   - Typed: `lidl-gen client signer_manager_module.lidl nim-lib/signer_manager_client.nim signer_manager_module`, then `newSignerManagerClient(origin = "muster_module")` (§3; not generated here).
   - Raw: a new `src/wallet/signer_lp.nim` shaped like `lez_lp.nim`, with `lp_client_create("signer_manager_module", "muster_module", nil, nil)`.
5. **Seam change.** Muster's `Keystore` seam has a synchronous `sign`, but no module offers one to a requester. The flow is request, then a human approves, then fetch. Model it like the LEZ proving pump:
   - `requestSignature(intent)` → `signer_manager_module.request_approval(intent_json)` → `{ok, handle, receipt, state}`; persist `{handle, receipt}`.
   - On the intents tick: `approval_status(handle, receipt)` → `{ok, state, reason?}`, `state` one of `offered`, `rendered`, `signing` (a device is working) or `settled`, and a settled one's `reason` one of `approved`, `rejected`, `expired_no_ack`, `cancelled` (from `approval.rs`).
   - When it is settled `approved`: `fetch_result(handle, receipt)` → `{ok, signed:[…]}`, then `ack_result(handle, receipt)`. `cancel_approval(handle, receipt)` if Muster gives up.
   - Also `subscribe("approval_settled")` (and `approval_progress`) for a faster wake-up, but keep the polling (§4).
6. **Leg mapping** (`request_approval` intent `{address, purpose, legs}`, unchanged from the keystore's, [specs §intent][sm-intent], [keystore specs][ks-req]):

   | Muster signature | Leg | Why |
   |---|---|---|
   | Safe owner approval (`safeTxHash`, EIP-712) | `typed_data` | The manager computes the hash itself and renders every SafeTx field. Not `digest`, which shows the human an opaque hash and which a signer that shows requests on its own screen (a device) refuses |
   | EIP-155 transaction | `tx` with `chain_id` | Prefer `tx_sender_module.send` (next step) |
   | EIP-191 message | `message` | — |

   The account may be held by several signers (the keystore, a Keycard, a Keycard Shell). The person can pick which one signs (`choose_signer`, Tier A), and the manager checks every signature against the account before you can collect it ([specs §flow][sm-flow]).
7. **Broadcasting.** Neither the manager nor the keystore touches the network. `tx_sender_module` is "the one EVM transaction sender on the device: one nonce ledger", so broadcasting Muster's own signed transactions bypasses that ledger. For transactions, call `tx_sender.send` as the requester. It returns the signer manager's `handle`: escort the user with `evm.signing.approve`, then poll `send_status`. Alternatively, the UI hands the calls to `eth_wallet_ui` with `evm.transactions.send`. Keep `signer_manager_module.request_approval` for non-transaction signatures (Safe owner signatures, EIP-712).
8. **UI flow.** The `muster_module` method returns the handle. QML calls `logos.request("evm.signing.approve", {handle}, cb)`. The shell brings `evm_signer_ui` forward, the user approves with the vault password (or a card PIN, or nothing inside an unlock), and the shell returns the user to Muster. The module's pump picks up the result. If the wallet is locked, raise `wallets.unlock` before requesting (§5).
9. **First test.** Call `signer_manager_module.caller_identity()` from `muster_module` inside Basecamp and expect `identity: "muster_module"`. Muster (protocol-0.2 glue) calling a protocol-0.9 module is proven for **delivery v0.3.0 in the standalone runner** (`scripts/ui-parity.sh` 8/8, 2026-10-01). Signer-manager attribution from a 0.2-generation caller is **unverified**, in the runner and in Basecamp.

### 7.3 Sketch: Monero

- **Go through `monero_wallet_backend`, not the core.** Add `{"name":"monero_wallet_backend","version":"~0.2.0"}`. The catalog has `0.2.0` (2026-11-28), which a `~0.1.0` range does **not** admit, and every 0.2.0 Monero module requires its siblings at `~0.2.0`. Its manifest pulls `monero_wallet_core_module ~0.2.0` and `monero_node_module ~0.2.0`, and the node module now requires `tor_module ~0.2.0` (the shared Tor, [`../stacks/platform.md`](../stacks/platform.md#shared-tor-tor_module-and-tor_ui)). `monero_node_module` names `monerod_module` as an optional dependency, which Basecamp offers pre-ticked and both hosts load when it is installed (§1). Its Nim client compiled at 0.1.x; the three methods 0.2.0 added are plain `tstr` calls, but it was not re-run (§3).
- **Calls:**
  - Reads (open to any caller): `wallet_status`, `balances(account)`, `receive_info(account)`.
  - Spend: `prepare_send({address, amountXmr, accountIndex?})` returns `{ok, requestId}`. Poll `send_status(requestId)` until it reaches `previewed`. Until the wallet has moved onto Tor (the default "Use Tor for" catches up directly first), it answers `{ok:false, code:"waiting_for_tor"}`; check `wallet_status().waitingForTor` first ([`../stacks/monero-wallet.md`](../stacks/monero-wallet.md) §5).
  - The approver (`monero_wallet_ui`) runs `confirm_send`.
  - Events: `send_status_changed(request_id, state)`, `balance_changed`, `wallet_state_changed`.
- **Unlock.** The wallet must be open. Opening it is a custodian method (`open_wallet`), so the UI escorts the user with `monero.wallet.unlock {wallet}`. Monero does not use the signer manager or `wallets.unlock`: its password still goes UI → backend → core. From reading its backend, `monero_wallet_ui` follows only the send it prepared itself, so it does not show a send a third party prepared (not run). There is no confirm intent; `list_sends` is documented as what "a headless approver polls".
- **Why not `monero_wallet_core_module` directly.**
  - It has no caller gate, still at 0.2.0: any loaded module can create and commit transactions on the open wallet, with no password, which bypasses the backend's approver. Treat that as a platform gap, not a feature.
  - It holds one open wallet shared with the backend, so two drivers race each other.
  - Its Nim client does not compile as generated (`addr`).

---

[bc]: https://github.com/logos-co/logos-basecamp/tree/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9
[int]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md
[int-providers]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md#L52
[int-limits]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/docs/app-to-app-intents.md#L203-L217
[bc-policy]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/main.cpp#L165-L216
[cfg]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/docs/configuration.md
[cfg-interface]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/docs/configuration.md#L88-L115
[cfg-codegen]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/docs/configuration.md#L117-L149
[cfg-conc]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/docs/configuration.md#L151-L212
[cfg-deps]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/docs/configuration.md#L273-L310
[cfg-optdeps]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/docs/configuration.md#L311-L365
[cfg-provides]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/docs/configuration.md#L367-L481
[cfg-platforms]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/docs/configuration.md#L683-L720
[parse]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/lib/parseMetadata.nix
[parse-overrides]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/lib/parseMetadata.nix#L295-L314
[parse-hostsvc]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/lib/parseMetadata.nix#L368-L400
[common-deps]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/lib/common.nix#L167-L200
[mk-nim]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/lib/mkLogosModule.nix#L647-L692
[mk-lidl]: https://github.com/logos-co/logos-module-builder/blob/3a64943fe6827bab4c4686fb35c37d24d5df0710/lib/mkLogosModule.nix#L958-L985
[pr226]: https://github.com/logos-co/logos-module-builder/pull/226
[dep-gate]: https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/dependency_gate.h#L8-L24
[lp-pin]: https://github.com/logos-blockchain/lez-programs/blob/543563af88b5638e308a981106fd821690227011/flake.nix#L36-L59
[ll-gate]: https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/module_manager.cpp#L838-L898
[ll-derived]: https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/module_manager.cpp#L466-L504
[ll-inflight]: https://github.com/logos-co/logos-liblogos/commit/7d372f567f69e1946668966cd759e473fd15117a
[ll-loaddeps]: https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/logos_core.h#L72-L94
[bc-loadpolicy]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/CoreModuleManager.cpp#L92-L98
[bc-coredeps]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/PluginLoader.cpp#L137-L222
[bc-optsel]: https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/OptionalDependencyPreview.h#L215-L220
[bc-452]: https://github.com/logos-co/logos-basecamp/pull/452
[bc-453]: https://github.com/logos-co/logos-basecamp/pull/453
[bc-455]: https://github.com/logos-co/logos-basecamp/pull/455
[bc-462]: https://github.com/logos-co/logos-basecamp/pull/462
[bc-469]: https://github.com/logos-co/logos-basecamp/pull/469
[bc-472]: https://github.com/logos-co/logos-basecamp/pull/472
[bc-474]: https://github.com/logos-co/logos-basecamp/pull/474
[bc-479]: https://github.com/logos-co/logos-basecamp/pull/479
[a6]: https://github.com/corpetty/logos-module-atlas/issues/6
[dl-resolve]: https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.h#L64-L83
[dl-start]: https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.h#L85-L94
[pmui-local]: https://github.com/logos-co/logos-package-manager-ui/blob/8b67bf0213596e021d441e5d1d43f857142003b6/src/PackageManagerBackend.cpp#L1243-L1262
[lidl-readme]: https://github.com/logos-co/logos-lidl/blob/2043d8bf94c6bfee3781f96ad088e8c13ec36038/README.md
[lidl-optdeps]: https://github.com/logos-co/logos-lidl/commit/c0d9f9c
[lm]: https://github.com/logos-co/logos-module/blob/f71d16ddc5779b50b188b3a3928a37c9ce90b2a1/README.md
[lgx-readme]: https://github.com/logos-co/logos-package/blob/c25a1167578aef5cbd9a9b6f822ffe2ae4fd6a89/README.md
[cpp-surfaces]: https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/README.md#L273-L345
[cpp-universal]: https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/README.md#L347-L427
[cpp-events]: https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/README.md#L477-L508
[cpp-lpclient]: https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/cpp/logos_lp_client.h#L268-L299
[cpp-lpsub]: https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/cpp/logos_lp_client.h#L376-L415
[cpp-caller]: https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/cpp/logos_caller.h#L86-L110
[cpp-reject]: https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/cpp-generator/generator_lib.cpp#L840-L896
[rs-modules]: https://github.com/logos-co/logos-rust-sdk/blob/040e94e83873249dc5f27da8c2a01c3dcaaa630d/README.md#L40-L125
[rs-events]: https://github.com/logos-co/logos-rust-sdk/blob/040e94e83873249dc5f27da8c2a01c3dcaaa630d/README.md#L127-L142
[rs-caller]: https://github.com/logos-co/logos-rust-sdk/blob/040e94e83873249dc5f27da8c2a01c3dcaaa630d/README.md#L162-L189
[rs-origin]: https://github.com/logos-co/logos-rust-sdk/blob/040e94e83873249dc5f27da8c2a01c3dcaaa630d/README.md#L191-L216
[rs-reject]: https://github.com/logos-co/logos-rust-sdk/blob/040e94e83873249dc5f27da8c2a01c3dcaaa630d/src/args.rs#L270-L306
[rs-fold]: https://github.com/logos-co/logos-rust-sdk/blob/040e94e83873249dc5f27da8c2a01c3dcaaa630d/src/plugin.rs#L554-L566
[nim-ffi]: https://github.com/corpetty/logos-nim-sdk/blob/6077eb70a8709dccf3d60601121dbf66e794b89c/src/logos_sdk/ffi.nim
[nim-plugin]: https://github.com/corpetty/logos-nim-sdk/blob/6077eb70a8709dccf3d60601121dbf66e794b89c/src/logos_sdk/plugin.nim#L54-L148
[nim-gen-provider]: https://github.com/corpetty/logos-nim-sdk/blob/6077eb70a8709dccf3d60601121dbf66e794b89c/lidl-gen/gen.nim#L135-L180
[nim-gen-client]: https://github.com/corpetty/logos-nim-sdk/blob/6077eb70a8709dccf3d60601121dbf66e794b89c/lidl-gen/gen.nim#L253-L290
[nim-claude]: https://github.com/corpetty/logos-nim-sdk/blob/6077eb70a8709dccf3d60601121dbf66e794b89c/CLAUDE.md
[qml-call]: https://github.com/logos-co/logos-view-module-runtime/blob/4c4297239f876802ae02e7810fe956967ea75a39/include/LogosQmlBridge.h#L153-L181
[qml-consumer]: https://github.com/logos-co/logos-view-module-runtime/blob/4c4297239f876802ae02e7810fe956967ea75a39/include/LogosQmlBridge.h#L108-L135
[qml-events]: https://github.com/logos-co/logos-view-module-runtime/blob/4c4297239f876802ae02e7810fe956967ea75a39/include/LogosQmlBridge.h#L320-L362
[qml-refusal]: https://github.com/logos-co/logos-view-module-runtime/blob/4c4297239f876802ae02e7810fe956967ea75a39/src/LogosQmlBridge.cpp#L71-L96
[abi-caller]: https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_module_impl.h#L192-L290
[abi-dispatch]: https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_module_impl.h#L61-L66
[lp-absent]: https://github.com/logos-co/logos-protocol/commit/0ec3cbef39d7eda31543a7c40f9e6fb1faee61a7
[cap-impl]: https://github.com/logos-co/logos-capability-module/blob/1a1b8b5a1167931afbf41ebaafbe76034e6357a0/src/capability_module_impl.cpp#L60-L168
[ks-tiers]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1482-L1517
[ks-caller]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1519-L1560
[ks-req]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1764-L1807
[ks-events]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1901-L1946
[ks-signer]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1284-L1309
[sm-readme]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/README.md#L1-L17
[sm-flow]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L17-L49
[sm-tiers]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L51-L69
[sm-configure]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L71-L91
[sm-intent]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L191-L204
[sm-wallets]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L224-L298
[sm-events]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L361-L372
[sm-cancel-emit]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/glue.rs#L728-L745
[sm-sweep]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/approval.rs#L301-L312
[txs-send]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/glue.rs#L69-L79
[txs-caller]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/glue.rs#L460-L472
[txs-approve]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/glue.rs#L1240-L1255
[xmrb-gate]: https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/gate.rs#L102-L131
[xmrb-send]: https://github.com/logos-co/logos-monero-wallet-backend/blob/34f2c86decec60d93df230653d2957f8432e74ee/rust-lib/src/glue.rs#L98-L110
[xmrc-jobs]: https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L332-L335
[xmrc-one]: https://github.com/logos-co/logos-monero-wallet-core-module/blob/590f065f28716ff0a51ca2e0fbfde255b936e890/src/wallet_runtime.cpp#L622
[m]: https://github.com/corpetty/muster/tree/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a
[m-meta]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/metadata.json#L1-L35
[m-flake]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/flake.nix#L22-L86
[m-flake-sed]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/flake.nix#L64-L86
[m-gen]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/nim-lib/muster_gen.nim#L310-L356
[m-deliv]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/src/transport/delivery.nim#L73-L190
[m-deliv-hdr]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/src/transport/delivery.nim#L1-L12
[m-deliv-cb]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/src/transport/delivery.nim#L96-L105
[m-lez]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/src/wallet/lez_lp.nim#L39-L75
[m-uimeta]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/ui/metadata.json
[m-ui-backend]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/ui/src/muster_ui_backend.cpp#L20-L70
