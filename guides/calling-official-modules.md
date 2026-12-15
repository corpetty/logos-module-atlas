# Calling an official module from your own module

How a third-party Logos module depends on, and calls, a module from the Basecamp 0.4.2 catalog: what to declare, how to get the contract, the call and event patterns in each SDK, what the callee learns about you, and when to hand the user to another app's UI instead. It ends with Muster as a worked example.

**Verified against** (2026-12-15): Basecamp `0.4.2` ([12e3506][bc]; the SDK set is 0.4.1's), logos-module-builder `0.4.0` (`c1572d8f`, which locks the same SDK set as `0.3.3`), logos-cpp-sdk `3bf5365c` (Basecamp's `05e14426` differs only in doctests), logos-rust-sdk `040e94e8`, logos-protocol `0.9.0` (`9d59f5de`), logos-view-module-runtime `9b8201cc`, liblogos `af19e519`, corpetty/logos-nim-sdk `70c586e7`, capability_module `0edae0e`, intents_module 0.1.0 (`76b1901`), signer_manager_module 0.2.2 (`8ed1bd9`), keystore_module 0.2.2 (`9b92401`), tx_sender_module 0.2.1 (`37629bb`), evm_signer_ui 0.2.2 (`56c343b`), monero_wallet_backend 0.2.1 (`96916f1`) and monero_wallet_core_module 0.2.1 (`b23632c`).

Everything marked **unverified** was not checked. Behaviour marked "measured on 0.3.2" comes from [#6][a6] and was not re-measured on 0.4.0. Nothing in this revision was built or run: the 0.4.0 facts come from reading the sources at the commits above. First written 2026-10-01 against Basecamp 0.3.1 (`aeb8192`), and revised for 0.3.2 (`f2fae63`).

Related pages:

- [`compatibility.md`](compatibility.md): which SDK and builder revisions must line up before any of this works.
- [`../stacks/key-custody.md`](../stacks/key-custody.md): the signer manager, the keystore, the signer app and the hardware signers.
- [`../stacks/evm-wallet.md`](../stacks/evm-wallet.md), [`../stacks/monero-wallet.md`](../stacks/monero-wallet.md): the wallet stacks.
- [`../stacks/platform.md`](../stacks/platform.md): capability_module, intents_module, the package modules and the module lifecycle.
- `../modules/<name>/README.md` and `../modules/<name>/<name>.lidl`: per-module cards and contracts.

---

## 0. Direct call, intent, or both

| You need… | Use | Why |
|---|---|---|
| Data or an action from another backend | **Direct call**: list it in `dependencies` and call it through a typed or raw lp client | Call directly when no person is involved and the target module is known and fixed: fetch, compute, store, or sign once approved ([intents_module design, "Intent or call?"][int-design-call]) |
| The user to decide, approve or see something in another app's UI | An **intent**. In 0.4.0 there are two paths: `logos.request` from your `ui_qml` view, or `intents_module.request` from a module (§6) | A request reaches only the providers on its own path. Since their releases for Basecamp 0.4.2, every catalog app that provides an intent answers through intents_module only, except `lez_wallet_ui` (`lez.choose_deposit_account`) and `blockchain_ui` (`blockchain.bridge`, `blockchain.receive_address`), so ask from your app's backend. The QML path goes away in 0.5 |
| Something installed | An **intent**: `packages.install` or `apps.install`, from a module (§6) | Basecamp 0.4.0 refuses every call to `package_manager` and `package_downloader` except its own and its two installer apps' backends (§1) |
| A signature that a human has to approve | **Both**: the backend calls `signer_manager_module.request_approval` (or `tx_sender_module.send`), and the UI raises `evm.signing.approve` with the returned handle | The design calls this "Signing has both": the wallet calls `signer_manager_module.request_approval` as work, and the only intent is getting a person to look at the request ([design][int-design-call]). See §5 |

---

## 1. `metadata.json` fields that matter

Field reference: [builder `docs/configuration.md`][cfg] at `0.4.0`. Parsing: [`lib/parseMetadata.nix`][parse].

| Field | What it does | Gotchas |
|---|---|---|
| `dependencies` | Generates a typed `modules().<name>` wrapper from the dep's published `.lidl`. The dep is auto-loaded before you. If it fails to load, you fail to load ([cfg][cfg-deps]) | Entries are `"name"` or `{name, version?, signer?}`. The flake input passed in `flakeInputs` must be keyed by the **module name**, e.g. `signer_manager_module = inputs.logos-signer-manager-module`. Every dep must publish `packages.<sys>.lidl`, or the build refuses it by name ([common.nix][common-deps]) |
| `version` (in a dep entry) | npm-style range, e.g. `"~0.2.0"`. **liblogos refuses to load you** if the installed dep does not satisfy it ([dependency_gate.h][dep-gate]) | Fails closed. Supports `^ ~ x * comparator-sets`. Hyphen ranges and prereleases (`1.0.0-dev` against a caret range) are refused. An unversioned dep is not gated at all. Basecamp's standalone mode loads an out-of-range dep "anyway", so a standalone run does not test your range |
| `signer` (in a dep entry) | A `did:jwk:` publisher pin. Carried into the manifest, checked by lgpm (`SignerMismatch`/`SignerUnknown`) | **Not enforced at load** ([dependency_gate.h][dep-gate]). Five current catalog releases are signed, all by one Logos key: the `lez-programs` packages ([`compatibility.md` §5](compatibility.md#5-lgx-packaging-and-installing-a-local-package)) |
| `optional_dependencies` | Same typed wrapper ([cfg][cfg-optdeps]). Never fails your load. **Loaded with you when it is installed** ([liblogos `LOGOS_LOAD_REQUIRED_AND_OPTIONAL`][ll-loaddeps], measured on 0.3.2 in [#6][a6]). `logosctl package install` does not install it, but Basecamp's install dialog offers it pre-ticked | See "Optional dependencies at install and load" below. A call to one that is installed but not loaded waits the caller's full deadline, then fails. Check for `object_unavailable`, or ask `modules_state.is_ready` first ([cfg][cfg-optdeps]) |
| `interface_dependencies` | Code against a contract shape and bind the provider at runtime (`bind_<iface>(name)`) | Objects only: `{name, file, input?, impl_class?}`. This is how a module uses intents_module: `{"name":"intents","input":"logos-intents-module","file":"contracts/intents.lidl"}`, then `modules().bind_intents("intents_module")` ([intents_module README][int-mod-ask]). Never list intents_module itself as a dependency |
| `dependency_overrides` | `{ "<dep>": { file, input?, impl_class? } }` forces the contract source, e.g. a vendored `.lidl` ([parse][parse-overrides]) | Satisfies the "must publish a `.lidl`" check. Bundling the dep into a standalone run still needs its flake input |
| `include` | Extra files staged into the package (licenses, side libraries) from the build's `lib/`. Can be overlaid per platform ([cfg §platforms][cfg-platforms]) | Keep the base `[]` and put per-OS files in `platforms` overlays |
| `capabilities` | **Decorative.** Nothing reads it ([parse][parse-hostsvc]) | The real privilege key is `host_services` (`token_registry`, `token_delivery`). It is restricted to `capability_module` at build time |
| `interface` | `universal` (C++ impl header → derived contract), `cdylib` (your code exports the module-impl C ABI: Rust, Nim), `legacy` (no glue). A core module with `main` + `legacy` is refused ([cfg][cfg-interface]) | Selects which consumer surface you get (next row) |
| `codegen` | `impl_header`/`impl_class` (universal), `lidl` (contract-first cdylib), `rust {crate, trait?, source?}`, `rep` (ui_qml backend), `consumer_api_style` (`lp`/`qt`), `nim {crate, main, staticlib, link}` ([cfg][cfg-codegen], [mkLogosModule nim][mk-nim]) | `codegen.nim.packages` (pinned nimble deps) is **still not upstream**. It lives in [logos-module-builder#226][pr226], which is still open |
| `backend` | **New in builder 0.4.0.** `"module"` runs a `ui_qml` app's `.rep` backend as a core module named `<name>_backend`, shipped in the app's `.lgx` ([cfg][cfg-backend]) | Only the app's view, and intents_module, may call it; its only callable method is `view_endpoint()`. The app's `provides`/`uses` are copied into the backend's own `metadata.json`. Needs a 0.4.0 host. Without it the backend runs in `ui-host`, which is deprecated |
| `concurrency` / `max_workers` | `"single"` (default, one handler at a time) or `"multi"` (bounded pool) ([cfg][cfg-conc]) | A blocking outbound `lp_invoke` inside a `single` handler stalls every other caller of your module |
| `provides` / `uses` | App-to-app intents. `ui_qml` on the QML path; app backends and core modules through intents_module (§6) | `uses` entries must be **objects**. `["x"]` parses but declares nothing, so every request fails `not_declared` |

### How a dependency gets installed

1. **Bundle time.** `nix build .#lgx` copies `dependencies` (with `version`/`signer`) into the `manifest.json`. The catalog index carries it, e.g. `tx_sender_module` 0.2.1 depends on `signer_manager_module ~0.2.0` (`registry.json` → `.modules[].dependencies`).
2. **Catalog install.** Package Manager is now built into Basecamp, and App Manager is a separate built-in app. Either one resolves the manifest list against the merged catalog through `package_downloader` ([downloader impl.h][dl-resolve]), then asks Basecamp with `basecamp.packages.confirm_install`. Basecamp's dialog shows what the plan brings and who signed each package, then the installer app installs exactly the approved plan ([intents doc §5][int-confirm]). What carried over from 0.3.2:
   - **Optional packages are offered, pre-ticked.** Available optional dependencies start checked; unavailable ones are disabled. Installing `monero_wallet_backend` this way took 4 packages on 0.3.2, `monerod_module` included ([#6][a6]).
   - **A dependency only Basecamp ships.** A dependency that no enabled catalog lists falls back to the installed copy ([#472][bc-472]).
3. **Your module cannot drive installs.** At startup Basecamp tells capability_module that only `core`, `package_manager_ui_backend` and `app_manager_ui_backend` may call `package_manager` and `package_downloader` ([main.cpp][bc-restrict]). In 0.3.2 a module could call `package_downloader.start()` and drive it. To have something installed, ask for `packages.install` or `apps.install` (§6).
4. **Local `.lgx` install (Package Manager's file picker).** Still installs **only that file**: "a file approval installs that file or nothing" ([PMUI README][pmui-approved]). Install the deps first, from the catalog or from local files.
5. **Load.** liblogos loads the deps first and applies the protocol-major gate and the version-range gate ([module_manager.cpp][ll-gate]). New in 0.4.0, Basecamp first re-hashes each installed package against its manifest and refuses one whose files changed ([`compatibility.md` rule 8](compatibility.md#0-the-rules-in-the-order-they-bite)). A missing dep surfaces as Basecamp's "Missing Dependencies" dialog. The newest version wins: when Basecamp's bundle carries a newer version of a module than the user's copy, the bundled one loads ([#479][bc-479]).
6. **Variants.** The catalog publishes only portable variants: `darwin-arm64`, `linux-amd64`, `linux-arm64`, and `windows-x86_64` for 58 of 75 packages. See [`compatibility.md` §4](compatibility.md#4-variants-portable-vs-dev).

**Nothing loads a core module after it is installed** (measured on 0.3.2, [#6][a6]). Not the install, not a Basecamp restart, and not a call to it. Basecamp loads core modules when a `ui_qml` app that depends on them opens. The Modules tab also has a manual load. [`../stacks/platform.md`](../stacks/platform.md) covers the lifecycle.

### Optional dependencies at install and load

Measured on Basecamp 0.3.2 and logosctl 0.3.0 ([#6][a6]). The 0.4.0 source agrees, with one addition in the last row.

| Step | What happens to an optional dependency |
|---|---|
| `logosctl package install` | Not installed |
| Basecamp "Install Package?" | Offered, and ticked by default when available (above) |
| Load, logosctl | Loaded if installed, transitively. `module load monero_wallet_backend` printed "Dependencies loaded: monero_wallet_core_module, monero_node_module, monerod_module". `monerod_module` is an optional dependency of `monero_node_module` |
| Load, Basecamp | `CoreModuleManager` loads with `LoadPolicy::RequiredAndOptional` ([CoreModuleManager.cpp][bc-loadpolicy]). Opening a `ui_qml` app runs `PluginLoader::loadCoreDependencies`: required dependencies, then the installed optional ones ([PluginLoader.cpp][bc-coredeps]) |
| Load fails or dep is absent | Logged and skipped. Your load still succeeds. An optional dep is admitted only if all of its own required deps are installed ([liblogos `LogosLoadDeps`][ll-loaddeps]). New in 0.4.0: one that fails the integrity check makes Basecamp load your module with `RequiredDeps` only, and liblogos logs an absent optional at info |

### When the callee is not loaded

Measured on Basecamp 0.3.2 ([#6][a6]):

- **A module-to-module lp call** to a module that is installed but not loaded blocks for the **caller's** timeout, then fails with `object_unavailable`. At the default it took 19.97 s. Under a 1.5 s budget it took 1.47 s. Pass a short timeout on any call to a dependency that may not be up.
- **`logosctl call`** instead fails fast with `MODULE_NOT_LOADED` (0.04 s), because the daemon checks first. CLI timing does not predict module-to-module timing.
- **`lp_get_methods` takes no deadline.** In a standalone runner it blocked about 20 s on a module the host did not have.
- **Unverified:** logos-protocol [`0ec3cbe`][lp-absent] makes a QtRO acquire for a module that nothing listens for give up after a 1 s grace instead of the full budget. Builders `0.3.3` and `0.4.0` pin a protocol that carries it (`9d59f5de`). [#6][a6] does not record which protocol the measuring caller embedded.

> **Pin a range on anything you call through raw lp.** An unversioned dep resolves to the newest catalog version, and nothing type-checks a raw `lp_invoke` or a positional event parse against the new contract. On 2026-12-02 the newest are `delivery_module 0.4.0`, `lez_core 0.8.0` and `blockchain_module 0.4.0`, and all three break callers of the version before:
>
> - **`delivery_module 0.4.0`** (`acfe102`, released 2026-12-01). `send` now returns the message hash. `messageSent`, `messagePropagated` and `messageError` lost their leading `requestId`, `messageError` gained a `kind` (`NotPropagated` or `NotStored`), and `messageQueued` is gone. It now requires `rln_module` (unversioned) instead of an optional `liblogos_rln_module`. 0.4.1 (`087f04a`, 2026-12-10) has the same code, signed. `messageReceived(messageHash, contentTopic, payload, source, timestamp)` is unchanged ([`delivery_module.lidl`](../modules/delivery_module/delivery_module.lidl)). `~0.3.0` and `^0.3.0` exclude it; `>=0.3.2` admits it.
> - **`lez_core 0.8.0`.** `create_new` and `open` take a `password` and `force_rpc`, every transfer takes `fee_params_json` and `dry_run`, `name()` and `version()` are gone, and `get_public_account_key` became `get_public_account_initial_key` ([`lez_core.lidl`](../modules/lez_core/lez_core.lidl)). `~0.5.0` stays on 0.5.x.
> - **`blockchain_module 0.4.0`.** `participate` gained `external_port`, and `blend_join_as_core_node` renamed its second parameter to `optional_service_note_id_hex`.
>
> A range does not protect you from a breaking patch release either, and two have shipped. `lez_core 0.5.1` dropped `statistics_path` from `create_new` and `open` and removed `token_elf`, `amm_elf` and `ata_elf`, so `~0.5.0` admits it. `blockchain_module 0.3.4` removed four config methods and dropped parameters from `participate`, `generate_key`, `add_key` and `remove_key`, so `~0.3.0` and `^0.3.2` admitted it.
>
> **An exact pin is the other edge.** Five catalog packages still declare `lez_core` exactly `"0.4.3"`: `amm_module`, `amm_ui`, `token_module`, `token_ui` and `oracle_module`. That is the legacy LEZ v0.2.x line (lez-programs' `flake.nix` at [`543563a`][lp-pin] calls it "LEZ v0.2.4 legacy wallet-ffi"). `lez_wallet_ui` 1.4.0 and `lez_explorer_ui` 1.4.1 declare `>=0.8.0`, and the catalog offers `lez_core` `0.4.0` to `0.8.0`. Rule 7 of [`compatibility.md`](compatibility.md#0-the-rules-in-the-order-they-bite) compares each dependency's range with the **one** installed `lez_core`, so by that rule the two groups cannot be co-installed ([dependency_gate.h][dep-gate]). That follows from reading the gate and the manifests. The runtime behaviour, and how liblogos reads a bare `0.4.3`, are **unverified**. If you depend on `lez_core`, pick the line you want and pin to it.

---

## 2. Getting a dependency's contract (`.lidl`)

A `.lidl` file is the language-neutral module contract. It declares the module name, version, `depends`, `method`s and `event`s. Its type vocabulary is `tstr`, `bstr`, `int`, `uint`, `bool`, `[T]`, `{tstr: T}`, `any`, `result` and `?T`. Each SDK has a codegen backend over the shared frontend ([logos-lidl][lidl-readme]), so a consumer generates typed callers **without building the dependency**.

```bash
# Every builder-made module flake exposes packages.<system>.lidl
nix build 'github:logos-co/logos-signer-manager-module/8ed1bd953ef41e16d28b247d8c9e673267d79412#lidl'
cat result/signer_manager_module.lidl    # → 46 methods, 10 events (counted in this repo's vendored copy)
```

- **Where it comes from** ([mkLogosModule][mk-lidl]):
  - `universal` modules: derived from the impl header (`logos-cpp-generator --header-to-lidl`).
  - contract-first `cdylib` modules: the committed `codegen.lidl`, normalised.
  - rust-first modules: derived from the trait.
  - Current bundlers also ship it as a root asset of the `.lgx`: `lgx extract X.lgx --assets-only` gives `assets/lidl/<name>.lidl` ([lgx README][lgx-readme]). Muster's July-generation `.lgx` (manifest `0.3.0`) carries no assets (checked 2026-10-01).
- **Interface contracts** live in the provider's repo, not in a module: intents_module's `contracts/intents.lidl` and `contracts/intent_provider.lidl` ([intents_module][int-mod]), and the signers' `signer.lidl` in `logos-signer-interface`, which signer_manager_module binds the same way.
- **This repo vendors them** at `modules/<name>/<name>.lidl`, built from each module's pin in `registry.json` (`.modules[].source.commit`, stamped in `modules/<name>/.contract-commit`). Use these to read a contract, or as a `dependency_overrides.file`.
- **Inspect a built plugin.** `nix build github:logos-co/logos-module#lm`, then `lm methods <plugin.so> --json` or `lm metadata <plugin.so> --json` ([logos-module README][lm]).
- **Parser skew.** Your builder parses every dep's `.lidl`, even deps you only call raw. `optional_depends` entered logos-lidl on 2026-09-07 ([c0d9f9c][lidl-optdeps]). An older builder cannot read a contract that uses it, so Muster strips the line with `sed` ([muster module/flake.nix][m-flake-sed]). On 2026-10-01 the keystore 0.1.0, monero-core, monero-backend and tx_sender contracts parsed with the June frontend (`logos-lidl@8c95d4f`) that Muster's builder resolves. Whether the 0.2.x contracts and signer_manager_module's parse with it is **unverified**.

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
- **`unknown_method`.** A provider refuses a call by returning `{code, message, origin}` as its result, and the generated wrappers fold the closed set `dispatch_failed`, `invalid_args` and `unknown_method` into `CallError` ([generator_lib.cpp][cpp-reject]). Providers built on cpp-sdk `3bf5365c`, rust-sdk `040e94e8` or the matching plugin-qt refuse an unknown name ([Basecamp #462][bc-462], [logos_module_impl.h][abi-dispatch]). That is 46 of the 75 catalog packages and, among the bundled modules, package_downloader, intents_module, package_manager_ui and storage_module. A provider on an older builder still answers a bare null, which a typed caller reads as the return type's default with an ok `CallError`. keystore_module 0.2.1, capability_module and package_manager are among those ([`compatibility.md` §1](compatibility.md#the-catalog-is-not-one-generation)).
- **Untyped escape hatch:** `modules().dynamic("x")` returns `logos::LpClient`. Use `nlohmann::json invoke(method, args, CallError*, int timeout_ms)` ([logos_lp_client.h][cpp-lpclient]).
- **Who called you:** `logos::currentCaller()` returns a `LogosCaller` with `isHost()` and `isModule(name)` ([logos_caller.h][cpp-caller]).
- **Intents from C++:** declare the `intents` interface dependency (§1), then `auto intents = modules().bind_intents("intents_module");` and `intents.request(…)`, `intents.onSettled(…)`, `intents.result(handle, receipt)`, as in [the intents_module README][int-mod-ask].
- The snake_case wrapper names (`request_approvalAsyncResult`) follow the README's `fooAsyncResult` rule. Not compiled here, so **unverified** for snake_case contracts.

### Rust — `interface: "cdylib"` + `codegen.rust` (logos-rust-sdk)

The builder supplies the SDK crate, runs `logos-lidl-gen` and emits `generated/provider_gen.rs`. There is no `build.rs` ([rust-sdk README][rs-modules]).

```rust
// The official tx_sender 0.2.0 does exactly this (glue.rs):
let raw = modules()
    .signer_manager_module
    .request_approval_with_timeout(&intent.to_string(), t)?;   // Result<String, LogosError>
modules().signer_manager_module.request_approval_async(&intent, |res| { /* Result<String, _> */ });
```

- The twins are `_async`, `_with_timeout` and `_async_with_timeout`, with a 20 s default deadline ([README][rs-modules], [tx_sender glue.rs][txs-request]).
- A provider's refusal reaches you as `Err(LogosError::PluginCallFailed)` ([plugin.rs][rs-fold]). The SDK's closed set is `dispatch_failed`, `invalid_args` and `unknown_method`, and a Rust provider answers an unknown name with `unknown_method` ([args.rs][rs-reject]). The caveat about older providers in the C++ section applies here too.
- To depend on a module whose contract you hold as a file, use `dependency_overrides: {"signer_manager_module": {"file": "contracts/signer_manager_module.lidl"}}`. Pass the flake input as well if a standalone run must bundle it.
- **Origin is automatic.** The scaffold bakes `LOGOS_MODULE_NAME` from the contract ([README "announced origin"][rs-origin]). Before that fix the Rust SDK announced `"core"`, which made a module look like the host anchor.
- **Who called you:** `logos_rust_sdk::current_caller()` returns `Unknown | HostAnchor | Module{name, instance} | Derived | Operator` ([README][rs-caller]). tx_sender's `caller_name()` is a worked example ([glue.rs][txs-caller]).
- Binding an `interface_dependencies` entry (intents_module, a signer) from Rust: signer_manager_module does it for `signer.lidl`. The exact Rust call shape was not read here, so it is **unverified**.

### Nim — `codegen.nim` + corpetty/logos-nim-sdk

Status: builder `0.4.0` builds `codegen.nim` with the Nim **stdlib only** ([mkLogosModule nim][mk-nim]). Third-party Nim packages, including the SDK itself, need the `codegen.nim.packages` hook from [PR #226][pr226]. Muster pins a fork that carries it.

| SDK piece | What you use it for |
|---|---|
| `logos_sdk/ffi` | Raw `lp_*` bindings: `lp_client_create(target, origin, nil, nil)`, `lp_invoke`, `lp_invoke_async`, `lp_subscribe`, `lp_token_save` ([ffi.nim][nim-ffi]) |
| `logos_sdk/plugin` | `newPluginProxy(target, origin = "core")` with `callSync`, `callAsync`, `callAsyncThen` (new: the result reaches a Nim closure) and `subscribe` ([plugin.nim][nim-plugin]) |
| `logos_sdk/api` | `saveToken`, `context()`, `emit` |
| `logos_sdk/bytes` | The `{"_bytes":"<b64url>"}` codec, shared with the Rust SDK |
| `lidl-gen` | `provider` (your module's export surface), `client` (typed wrapper per dependency), `driver` (Muster manifests) |

Generate a typed client the way Muster's `tools/regen.sh` does:

```bash
lidl=$(nix build --no-link --print-out-paths github:logos-co/logos-lidl#logos-lidl)
git clone https://github.com/corpetty/logos-nim-sdk && git -C logos-nim-sdk checkout 70c586e74acf33766a906b11e112ff103d0464eb
nim c -d:LIDL_INC:$lidl/include/lidl -d:LIDL_C_A:$lidl/lib/liblogos_lidl_c.a -d:LIDL_A:$lidl/lib/liblogos_lidl.a \
      --out:lidl-gen logos-nim-sdk/lidl-gen/lidl_gen.nim
./lidl-gen client signer_manager_module.lidl nim-lib/signer_manager_client.nim signer_manager_module
```

```nim
let sm = newSignerManagerClient(origin = "muster_module")   # NEVER rely on the default
let reply = sm.request_approvalOrRaise($intent)              # raising twin; request_approval() is lenient ("" on failure)
discard sm.approval_statusAsync(handle, receipt, proc (r: string) = onStatus(r))   # new at 70c586e7
```

The generated client now has an async twin per method, `<method>Async(…, done)`, which runs `done` exactly once, on the thread the ABI delivers results to ([nim-sdk README][nim-readme], [gen.nim][nim-gen-client]). `newSignerManagerClient` is what the generator's naming rule gives for `signer_manager_module` (`moduleStem` → `SignerManagerClient`). It was not compiled here.

**Verified 2026-10-01** with `nim check` against the SDK at `6077eb7` and the **0.1.x** contracts. Neither the 0.2.x contracts nor the SDK at `70c586e7` were re-run:

| Contract (0.1.x) | Result |
|---|---|
| `keystore_module` | Generates 36 methods and compiles |
| `tx_sender_module` | Generates 9 methods and compiles |
| `monero_wallet_backend` | Generates 32 methods and compiles |
| `monero_wallet_core_module` | Generates 19 methods but **does not compile**. The parameter `addr` (in `addressValid`) is a Nim keyword, and the generator does not escape it ([gen.nim][nim-gen-client]). Rename it by hand or patch the generator |

The `addr` problem stands at 0.2.0: `addressValid(addr: tstr, network: tstr)` is still in the contract, and `gen.nim` at `70c586e7` still escapes no keywords. That is from reading, not from a run.

Gaps to know about:

- **The default origin is `"core"`** in both `newPluginProxy` and every generated `new<X>Client` ([plugin.nim][nim-plugin], [gen.nim][nim-gen-client]). The Rust SDK had the same default before its fix, and its README says such a module "authorizes as the host at every callee" ([rust-sdk README][rs-origin]). The signer manager, the keystore and the monero backend refuse the host anchor (§5). Always pass `origin = "<your module name>"`. What the 0.4.0 runtime does with a Nim module's `"core"` origin was not tested here.
- The generated client has **no typed events**. Use `proxy.subscribe` or the raw `lp_*` calls.
- The provider surface exports only the protocol-0.2 module-impl ABI (7 symbols) and hard-codes `logos_module_get_protocol_version` to `"0.1.0"` ([gen.nim][nim-gen-provider]). This is the root of the Nim SDK skew in [`compatibility.md` §2](compatibility.md#2-the-unload-callback-crash-what-actually-happened). New at `70c586e7`: a handler's `Defect` is answered as `{"error": "internal error: …"}` instead of crashing the module.
- There is no `current_caller()` in Nim, because `logos_module_set_call_caller` is not exported. A Nim provider cannot tell who is calling it, so it cannot implement an intents provider's `deliver` check (§6).

### QML UI plugins (`ui_qml`)

| Shape | Call | Notes |
|---|---|---|
| QML only | `logos.callModuleAsync("signer_manager_module", "accounts", [], function(json) {...}, 30000)` | Holds the call until the module appears, and since 0.4.0 the deadline also bounds the remote call, which the SDK's 20 s default used to cut off ([LogosQmlBridge.cpp][qml-timeout]). The callback receives a JSON **string**. `logos.callModule(...)` is the synchronous form: avoid it at startup ([LogosQmlBridge.h][qml-call]). A provider's refusal comes back as the bridge's error payload: "Method not found" for `unknown_method`, "Call refused" for `invalid_args`/`dispatch_failed` ([LogosQmlBridge.cpp][qml-refusal]). **Deprecated in 0.4.0** (below) |
| C++ backend in `ui-host` (`interface: "universal"` + `codegen.rep`) | `modules().signer_manager_module.accounts()` | Qt-typed (`QString`, `qlonglong`). The dep must be in **the UI's** `dependencies` and flake inputs. evm_signer_ui 0.2.1 called the manager this way. `ui-host` is deprecated |
| C++ backend as a core module (`+ "backend": "module"`, builder 0.4.0) | The same calls, from `<app>_backend` | The view talks only to its backend, through the `.rep`. The backend is the app's identity for intents_module (§6). Needs a 0.4.0 host. This is how evm_signer_ui 0.2.2 calls the manager ([backend][esu-backend]) |

**Only allowlisted Qt imports (0.4.1).** A view may import `QtQuick`, `QtQml`, `QtCore` (with submodules), `QML`, `Qt.labs.folderlistmodel` and `Qt.labs.qmlmodels`, and no other Qt QML module, including through `Qt.createQmlObject` ([compatibility rule 10](compatibility.md#0-the-rules-in-the-order-they-bite)).

**QML access to core modules is deprecated.** In 0.4.0 a view's `logos.callModule`, `logos.callModuleAsync` and `logos.onModuleEvent` log, once per app, "DEPRECATED: … calls logos core from QML … QML access to logos core is removed in the next breaking release" ([LogosQmlBridge.cpp][qml-deprecated]). A view whose backend is a module gets a bridge with no core access at all. Move such calls into a backend module.

A view's bridge calls out "as an ADMITTED consumer, not as its host", under the view's own identity ([LogosQmlBridge.h][qml-consumer]). This is why `evm_signer_ui` 0.2.1 could hold the signer manager's approver role by name. From 0.2.2 the Signer calls as its backend, `evm_signer_ui_backend`, which signer manager 0.2.2 names by default (§5).

---

## 4. Events

| Language | Subscribe | Delivery thread / caveats |
|---|---|---|
| C++ | `modules().dep.onEventName([](const std::string& a, int64_t b) {...})`. Raw form: `LpClient::subscribe(event, cb)` returns an `LpSubscription` ([README][cpp-events], [lp_client.h][cpp-lpsub]) | At protocol 0.9, `onSubscriptionStatus` reports `Lost`, then `Armed` with a higher generation. That means the provider restarted, and the events in between are gone. intents_module asks requesters to treat outstanding handles as failed when that happens ([README][int-mod-ask]) |
| Rust | `let sub = modules().dep.on_event()?;` then `for ev in sub { DepClient::decode_event(&ev) }` in a spawned thread ([README][rs-events]) | The subscription owns its client share. It unsubscribes when dropped |
| Nim | `proxy.subscribe("approval_settled", cb, userData)` with `cb: proc(eventName, dataJson: cstring, userData: pointer) {.cdecl, gcsafe.}` | `cb` runs on a foreign thread. Do no Nim GC work there: copy `dataJson` into a queue and drain it on the module thread. `GC_ref` the object behind `userData`. This is Muster's `inbound_queue` pattern ([delivery.nim][m-deliv-cb]). The payload is a JSON array |
| QML | `logos.onModuleEvent("signer_manager_module", "accounts_changed")`, then `Connections { target: logos; function onModuleEventReceived(module, event, data) {...} }` ([LogosQmlBridge.h][qml-events]) | Accepted is not the same as live. `logos.pendingEventSubscriptions()` lists the ones not yet armed. Deprecated in 0.4.0 with the rest of QML core access |

The event plane carries **no auth token**, and every module's events reach every replica, so payloads must not hold secrets. The signer manager's events carry "Handles and ids only": `approval_offered(handle)`, `approval_settled(handle, state)`, `approval_progress`, `signed_without_asking(handle)` and the access and wallet events ([specs §Events][sm-events]). intents_module's `settled(handle)` carries the handle only, and its security notes say the event "can arrive before the reply", so read `result` once right after `request` and again on each `settled` ([security.md][int-sec-req]). An unacknowledged keystore offer expires as `expired_no_ack` with no announcement ([keystore specs §Lifecycle][ks-life]). Always back an event with polling.

---

## 5. Caller identity, `capability_module`, and permissions

### How a call gets attributed (Basecamp 0.4.0)

capability_module `0edae0e` changes only doctests and CI from 0.3.2's `1a1b8b5a`, so this is as it was.

1. **Anchor token.** The host loads your module and seeds its own token through `logos_module_accept_token`. In Nim this is `saveToken` → `lp_token_save`. If you drop this step, every outbound call is rejected ([nim-sdk CLAUDE.md][nim-claude]).
2. **First call to a target.** Your lp client asks `capability_module.requestModule(fromModuleName, target)`. capability_module then works through these checks ([impl.cpp][cap-impl]):
   - It takes **your name from the platform's caller document** (`logos::currentCaller()`), **not** from `fromModuleName`. That argument is dead ABI and only triggers a warning.
   - It refuses an unnamed caller.
   - It checks that the target is loaded.
   - It applies the access policy and any restriction registered for the target.
   - It mints a token and pushes it **to the target**, filed under your name (`informModuleTokenTo(…, moduleName=callerName, …)`).
3. **The call.** The target's generated glue resolves the token you present to your name. It pushes `{"kind":"module","name":"<you>"}` through `logos_module_set_call_caller` (protocol ≥ 0.6) for the duration of that dispatch ([logos_module_impl.h][abi-caller]). The handler reads this with `currentCaller()` or `current_caller()`.

The `caller_json` arms are `unknown`, `host`, `module{name, instance?}`, `derived{parent, leaf}` and `operator{name}`. An unrecognised arm reads as `unknown`. The ABI itself says "Nothing here is spelled 'verified'". A module name is **token-bound**, and the name is self-declared in unsigned metadata.

**Restrictions Basecamp 0.4.0 registers.** capability_module's own gate is fail-open for a target with no registered restriction. Basecamp now registers some at startup:

- `package_manager` and `package_downloader`: only `core`, `package_manager_ui_backend` and `app_manager_ui_backend` ([main.cpp][bc-restrict]).
- Each `"backend": "module"` app's backend (in the catalog, 21 of them: `accounts_ui_backend`, `bitcoin_wallet_ui_backend`, `bitcoind_ui_backend`, `blockchain_ui_backend`, `chat_ui_backend`, `delivery_demo_backend`, `eth_rpc_ui_backend`, `eth_wallet_ui_backend`, `evm_keystore_ui_backend`, `evm_signer_ui_backend`, `keycard_ui_backend`, `monero_wallet_ui_backend`, `monerod_ui_backend`, `openmetrics_ui_backend`, `storage_ui_backend`, `token_list_ui_backend`, `tor_ui_backend`, `uniswap_ui_backend`, `verified_proxy_ui_backend`, `zcash_wallet_ui_backend` and `zebrad_ui_backend`): only its own view, and intents_module ([PluginLoader.cpp][bc-backend]).

**Access policy.** Basecamp 0.4.0 still installs **none** by default, so enforcement is off ([main.cpp][bc-policy]). `--access-policy enforce` (or `LOGOS_ACCESS_POLICY=enforce`) is deny-by-default: a module may only call the modules it declares as dependencies. Declare every module you call in `dependencies`, or your module breaks under `enforce`. `optional_dependencies` count as declared ([module_manager.cpp][ll-derived], read from the source and not exercised). Two things do **not** work under `enforce` in 0.4.0: a `ui_qml` app's calls to its own backend, and every request and delivery through intents_module, because neither is a dependency edge ([intents doc §9][int-9]).

### What the official wallet modules do with the caller

| Module | Gate | What a third-party module (e.g. `muster_module`) can do |
|---|---|---|
| `signer_manager_module` 0.2.2 ([specs §Roles][sm-tiers]) | **A** (approver, default `evm_signer_ui_backend`, the Signer app's backend): `pending`/`acknowledge`/`choose_signer`/`approve`/`reject` and the wallet settings. **B** (any *named* module): `request_approval`/`approval_status`/`fetch_result`/`ack_result`/`cancel_approval`, `roster`, `request_open`/`request_unlock`, `wallets`, `data_key` (its own keys only). **C** (ungated): `accounts`, `signers`, `caller_identity`, and `configure` "for now". **D** (custodian, default `evm_keystore_ui_backend`, the Keys app's backend): `open_accounts`, `unlock`, `lock`. The host anchor "is never a named module". Up to 0.2.1 the defaults were the apps' views, `evm_signer_ui` and `evm_keystore_ui`, which 0.2.2's Signer and Keys apps no longer call as ([gate.rs][sm-022-gate]) | Read accounts (C). **Request** signatures (B): the same intent as the keystore's, with legs `tx`, `message`, `digest`, `typed_data` and `psbt`; at most 4 pending per requester, 16 in total, 64 KiB per intent ([specs §The intent][sm-intent]). Ask for an unlock on terms (`request_unlock {account, ttlMs?, count?, apps?, confirm?, reason?}`), which a person grants or narrows ([specs §Terms][sm-terms]). It can **never** approve, and it never sees a key |
| `keystore_module` 0.2.2 ([specs §tiers][ks-tiers]) | Tier **B** is still open to any named module. Tier **D**'s default custodian is now `evm_keystore_ui_backend`; the Keys app's view is refused. New Tier **M** (`sign`, `unlock`, `database_key`, …): only the configured manager, default `signer_manager_module` ([specs §Who may call][ks-tier-m]) | Reads (C). `request_approval` still answers, but **nothing in the catalog approves it**: evm_signer_ui 0.2.2 calls only `signer_manager_module` ([backend][esu-backend]), and an offer nobody acknowledges settles `expired_no_ack` after 60 s ([specs §Lifecycle][ks-life]). The keystore says its approval flow "keeps working until its last caller has moved to the manager". Go through the manager |
| `tx_sender_module` 0.2.1 | Records the attested caller on every row and appends it to the human-facing claim line: "the module that asked as the runtime attested it" ([glue.rs][txs-send], [caller_name][txs-caller]) | `send(request_json)` reserves nonces and asks **signer_manager_module** for **one** approval. It returns `{ok, pending:true, requestId, handle}`, where `handle` is the manager's, and **never a hash**. Refused with `code: "locked"` while the account's wallet is locked. Poll `send_status`: "this call IS the broadcast" |
| `monero_wallet_backend` 0.2.1 | Custodian/approver default `monero_wallet_ui_backend`, the wallet app's backend; the app's view is refused, and a saved `roles.json` naming it is read as naming the backend. `prepare_send` is open to any **named** module, which is recorded as the send's `requester`. `cancel_send` is the requester's or an approver's. `confirm_send` is approver-only. The host anchor is refused ([gate.rs][xmrb-gate]) | `prepare_send({address, amountXmr\|amount, priority?, accountIndex?})` returns a `requestId`, or `code: "waiting_for_tor"` while the wallet has not moved to Tor. Poll `send_status` until `previewed`. A human confirms: since 0.2.1, ask the wallet app for `monero.wallet.review_send {requestId}` from your backend (§6.4), right after preparing it (a preview expires after 120 s). At most one send is in flight, so `cancel_send` it on any refusal ([glue.rs][xmrb-send]) |
| `monero_wallet_core_module` 0.2.1 | **None.** The source at the pin still has no caller check ([wallet_runtime.cpp startJob][xmrc-jobs]) | Anything, including `startJob("create_transaction")` and `startJob("commit_transaction")` on whatever wallet is open, and, new in 0.2.1, [`deleteWallet(name)`](https://github.com/logos-co/logos-monero-wallet-core-module/blob/b23632c79c40070df4516ca94f1c28e4f12b4d98/src/wallet_runtime.cpp#L1108-L1141), which removes the files of any wallet that is not open for good. It is **one engine with one open wallet** ("a wallet is already open; close it first", [wallet_runtime.cpp][xmrc-one]). See the warning in §7.4 |

**What this means for a module that requests signatures.**

- **Ask the signer manager, not the keystore.** The method names and shapes are the keystore's, "so a requester or an approver changes only the module it calls" ([signer manager specs][sm-purpose]). The manager parses and renders the request, has the account's signer sign (the keystore, a Keycard, a Keycard Shell), and checks every signature before you can fetch it.
- Your module name is what the human sees on `acknowledge` (`requester`) and in tx_sender's claim line. Your `purpose` text is shown as *your claim*, apart from the manager's own lines, never as fact.
- **Announce your real name.** `"core"` and `"capability_module"` are role labels for the host anchor. A module that announces one of them "authorizes as the host at every callee" ([rust-sdk README][rs-origin]). The manager, the keystore and the monero backend refuse the host anchor at their request tiers.
- **Do not call `configure`** on either the manager or the keystore. It is ungated, but it is *total*: a role the document does not name is held by nobody. It is a documented, deliberate exposure, not an API ([manager][sm-tiers], [keystore][ks-tiers]).
- **The `receipt` is returned exactly once.** It alone authorises `fetch_result`, so persist it with the request.
- **Check attribution first.** Call `signer_manager_module.caller_identity()` and expect `{"ok":true,"kind":"module","identity":"<your name>",…}` ([specs §API][sm-api]). If you see `host` or `unknown`, your origin or token plumbing is wrong.
- **An unlock is the only way to sign unseen**, and only on terms a person set in the signer app. An unlock covering your module "without asking" has requests "signed as it arrives, unseen" and announced by `signed_without_asking` ([specs §Terms][sm-terms]). An unlock for any app (`"*"`) needs confirmation.

---

## 6. App-to-app intents (handing the user to another app)

### 6.1 Two paths in 0.4.0

Basecamp 0.4.0 runs intents_module in every build, beside the QML intent path it had before, and "each side sees only its own providers" ([intents doc §9][int-9]):

| | QML path | intents_module |
|---|---|---|
| Who asks | An app's view: `logos.request(intent, params, cb)` | A module: an app's `<app>_backend`, or a core module, through `bind_intents("intents_module")` |
| Declared in | `uses` in the app's `metadata.json` | `uses` in the asking module's own `metadata.json`, plus the `intents` interface dependency (§1) |
| Providers it reaches | `ui_qml` apps that handle the intent in QML. In the catalog that is `lez_wallet_ui` (`lez.choose_deposit_account`) and `blockchain_ui` (`blockchain.bridge`, `blockchain.receive_address`), whose view still answers them though the app has a backend module | App backends and core modules that implement `deliver`: Package Manager, App Manager and Basecamp's own intents, and since their releases for 0.4.2 every other catalog provider: the EVM, Keycard, Bitcoin, Monero, Zcash, Tor, token-list and verified-proxy apps |
| When the person sees it | At once, whoever made the app | When the person clicked or pressed a key in the asking app's screen within the last 2 s, or the asking package ships with Basecamp. Anything else waits in a pending list that Basecamp does not show yet, and expires after 30 minutes as `cancelled` |
| Under `--access-policy enforce` | — | Every request and delivery refused |
| Future | Turned off in 0.5 | The only path from 0.5 |

So: **ask from your app's backend, on the person's click**, for every catalog intent except `lez.choose_deposit_account`, `blockchain.bridge` and `blockchain.receive_address`, and for the installer intents. That needs builder 0.4.0 and `"backend": "module"`. A view's `logos.request` reaches only `lez_wallet_ui` and `blockchain_ui`; to the others it ends as `timeout` (for the Signer, [evm_signer_ui specs][esu-qml]). Do not raise intents from a third-party core module: "unless it ships with Basecamp, what it asks waits until it expires. A module asking on an app's behalf has no click behind it, so ask from the app's own backend, in response to the click" ([intents_module README][int-mod-present]).

### 6.2 The QML path

Sources: [`docs/app-to-app-intents.md` @ 0.4.0][int] and the Basecamp `CLAUDE.md` "App-to-app intents" section.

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
  - The user confirms every cross-app dispatch. Basecamp shows one chooser at a time, whichever path asks.
  - The broker mints a separate dispatch id, so a provider cannot forge or enumerate requests.
- **No enumeration:** `unavailable` deliberately merges "nothing installed" with "denied", on a 400 ms floor.
- **Deadlines:**
  - A dispatch that no handler accepts times out at 20 s.
  - An accepted one has a **10-minute backstop**. Answer when the work has *started*, not when a chain confirms it.
- **Navigation:** when the provider answers, the shell returns the user to the requester. `"handoff": true` on the provider side opts out of that.
- **Params:** the provider's `params` are enforced just before dispatch (`bad_request`). Extra fields pass through.
- **Restricted intents:** all three `basecamp.packages.confirm_*` are now restricted to the installer apps and their backends. To get something installed, ask for `apps.install` or `packages.install` instead. Whether a view's `logos.request("packages.install")` reaches Package Manager, whose provider side is its backend, is **unverified**.
- **Not signed.** A name is a claim, and the provider renders what is signed ([§6 limits][int-limits]).

### 6.3 intents_module

Sources: the [intents_module README][int-mod] and [design][int-design] at `76b1901`, and [§9 of the intents doc][int-9].

```cpp
// metadata.json: "interface_dependencies":[{"name":"intents","input":"logos-intents-module","file":"contracts/intents.lidl"}],
//                "uses":[{"intent":"packages.install"}]
auto intents = modules().bind_intents("intents_module");
intents.onSettled([](const std::string& handle) { /* pull its result */ });
auto t = json::parse(intents.request("packages.install", R"({"name":"signer_manager_module"})"));
// t: { ok, handle, receipt } or { ok:false, error: not_declared | failed }
auto r = json::parse(intents.result(t["handle"], t["receipt"]));   // now, and again on each settled(handle)
// { ok, state: "pending" } or { ok, state: "settled", result: { ok, data, error } }
```

Package Manager's backend reads `name` from the params and shows that package; the person's click on Install there raises the install dialog ([PackageManagerBackend.cpp][pmui-deliver]). Its `provides` entry declares no `params`, so nothing checks them before delivery.

- **Asking.** `request` answers at once with a handle and a receipt. The result is pulled with the receipt and only the requester can read it. Results are kept 10 minutes or until `cancel(handle, receipt)`. Limits per requester: params of at most 1 MiB, 16 requests open, 4 in the pending list. More than 20 at once, or 5 a second sustained, is refused as `failed` ([README][int-mod-ask]).
- **Providing.** List the intent in `provides` (with `params` and an optional `result` shape), implement `deliver(dispatch, intent, params_json, requester)`, accept it only when `logos::currentCaller().isModule("intents_module")`, and return `{"ok":true}` within 5 seconds. Answer later with `respond(dispatch, ok, data_json, error)`. Have the person confirm anything that matters in your own view first: "Being picked in the chooser approves nothing", and a requester's `cancel` does not stop a provider that already started ([security.md][int-sec-req]).
- **Restarts.** If intents_module restarts, its requests are gone and `result()` answers `unknown_handle`. Treat outstanding handles as failed when your subscription's generation changes.
- **No presenter, no requests.** Until the host claims the presenter role, every request is `unavailable`. Basecamp claims it at startup. If it cannot, it unloads the module and only the QML path runs.

### 6.4 Intents in the catalog

From each pinned `metadata.json`, via `registry.json` on 2026-12-15. A provider marked *(backend)* answers only through intents_module; `lez_wallet_ui` and `blockchain_ui` are the catalog providers left on the QML path: `blockchain_ui` 0.4.3 has a backend module, but its view [asks](https://github.com/logos-blockchain/logos-blockchain-ui/blob/98a371064f8fb7efcb4c3cc81e6454d5825d0ac3/src/qml/BlockchainView.qml#L74-L81) and [answers](https://github.com/logos-blockchain/logos-blockchain-ui/blob/98a371064f8fb7efcb4c3cc81e6454d5825d0ac3/src/qml/BlockchainView.qml#L176-L183) with `logos.request` and `onIntentRequested`. A `"backend": "module"` app is not on intents_module by that alone: check where its code asks and answers. A request reaches only the providers on its own path. Since the releases of 2026-12-14 every catalog app that asks for an intent does so from its backend too, so the apps meet; on 2026-12-11 the token-list, verified-proxy, Tor, Zcash, Monero and Uniswap apps were still on the QML path, out of the others' reach. The last two rows are Basecamp's bundled installer apps.

| Intent | Provider | Params | Handoff | Used today by |
|---|---|---|---|---|
| `evm.signing.approve` | `evm_signer_ui` *(backend)* | `handle`: "The signer manager's own name for the approval record to show" | no | `eth_wallet_ui`, `uniswap_ui`, `bitcoin_wallet_ui` |
| `wallets.unlock` | `evm_signer_ui` *(backend)* | `seeds?`, `signer?`, `openHandle?` (a `request_open` handle, shown for consent) | no | `eth_wallet_ui`, `uniswap_ui`, `bitcoin_wallet_ui`, `evm_keystore_ui`, `keycard_ui` |
| `keystore.accounts.open` | `evm_keystore_ui` *(backend)* | `handle`: "The signer manager's name for the open or unlock request to decide" | no | — |
| `evm.transactions.send` | `eth_wallet_ui` *(backend)* | `calls[{to, value?, data?, gasLimit?, label?, meta?}]`, `purpose`, `chainId?`, `from?`, `tier?` | no | — |
| `evm.accounts.manage` | `evm_keystore_ui`, `keycard_ui` (two providers, so a chooser; both *(backend)*) | — | yes | `eth_wallet_ui`, `uniswap_ui`, `bitcoin_wallet_ui` |
| `monero.wallet.send` | `monero_wallet_ui` *(backend)* | `address`, `amount` (XMR, at most 12 decimals) | yes | — |
| `monero.wallet.review_send` | `monero_wallet_ui` *(backend)* | `requestId`: a send the requester itself prepared with `monero_wallet_backend.prepare_send`. `ok` with `{requestId, txids}` once broadcast; `failed` is no proof nothing went out, so check `send_status` before preparing again | no | — |
| `monero.wallet.unlock` / `zcash.wallet.unlock` | `monero_wallet_ui` / `zcash_wallet_ui` *(both backend)* | `wallet` | no | — |
| `monero.accounts.manage` / `zcash.accounts.manage` | `monero_wallet_ui` / `zcash_wallet_ui` *(both backend)* | — | yes | — |
| `monero.node.configure` / `zcash.node.configure` / `bitcoin.node.configure` | `monerod_ui` / `zebrad_ui` / `bitcoind_ui` *(all backend)* | `network?` | yes | the matching wallet UI |
| `evm.rpc.configure` / `evm.token_lists.configure` / `evm.verified_routing.operate` / `tor.manage` | `eth_rpc_ui` / `token_list_ui` / `verified_proxy_ui` / `tor_ui` *(all backend)* | — | yes | wallet UIs (and `eth_rpc_ui` for verified routing) |
| `blockchain.bridge` / `blockchain.receive_address` | `blockchain_ui` (QML path) | see [blockchain-lez.md](../stacks/blockchain-lez.md) | — | `lez_wallet_ui` (`blockchain.receive_address`) |
| `lez.choose_deposit_account` | `lez_wallet_ui` (QML path) | see [blockchain-lez.md](../stacks/blockchain-lez.md) | — | `blockchain_ui` |
| `packages.show` / `packages.install` | `package_manager_ui` (bundled; its backend, through intents_module) | — | yes | Basecamp |
| `apps.install` / `apps.search` | `app_manager_ui` (bundled; its backend, through intents_module) | — | — | Basecamp |

There is no Bitcoin unlock intent: `bitcoin_wallet_ui` uses `wallets.unlock` and `evm.signing.approve`, because the signer app shows every family's requests. Despite its name, `evm.signing.approve` takes any signer-manager handle.

### 6.5 The pattern, and when to hand off

The copyable pattern is **backend requests, view escorts**:

1. The backend calls `signer_manager_module.request_approval` (or `tx_sender_module.send`) and gets a `handle`.
2. In response to the person's click in the view, the backend asks intents_module for `evm.signing.approve {handle}` (§6.3). The signer app acknowledges that handle with the manager, shows the manager's lines, and answers the intent when the record settles ([backend][esu-intent]). A handle the manager does not hold, such as a keystore handle, is answered `bad_request`.
3. If `tx_sender_module.send` answers `code: "locked"`, ask for `wallets.unlock` the same way first, then retry.
4. The backend polls `approval_status` (or `send_status`) and fetches the result with its receipt. If the user ignores the escort, the signer app still lists the request through the manager's `pending` and `approval_offered`.

Hand the user to another app when a person must decide, confirm or choose, or when you must not know who provides the action ([design][int-design-call]). Do not use an intent to get data, or to call a module you already know: call it.

---

## 7. Worked example: Muster

Muster is `corpetty/muster`. It has a Nim core module (`module/`) and a QML UI (`ui/`). The citations below are for `main` at [`feeb09ae`][m] (2026-12-01). It already calls the official EVM wallet modules. What follows is what it does, what 0.4.0's catalog breaks, and how to move it onto the signer manager. These steps edit files in the Muster repo; do them there, not here. Nothing below was built or run.

### 7.1 How Muster calls the official modules today

| File | What it does |
|---|---|
| [`module/metadata.json`][m-meta] | `type: core`, `interface: cdylib`, `codegen.lidl` + `codegen.nim` with `packages` (logos-nim-sdk `e57bbefe`, nim-eth, nim-web3, …). `dependencies`: `delivery_module >=0.3.2`, `lez_core ~0.5.0`, `keystore_module ~0.1.0`, `eth_rpc_module ~0.1.0`, `tx_sender_module ~0.1.0`. `optional_dependencies` include `monero_wallet_backend ~0.1.0`, `modules_state ~0.1.0`, `storage_module ~3.0.2` |
| [`module/flake.nix`][m-flake] | Builder is still the fork `corpetty/logos-module-builder@c10a94c`, with every SDK input overridden to the protocol-**0.2.0** generation. It pins `logos-evm-keystore-module@2318c679` and `logos-evm-tx-sender-module@7cd2fead`, the 0.1.0 releases |
| [`src/transport/delivery.nim`][m-deliv] | `lp_client_create("delivery_module", "muster_module", nil, nil)` with an explicit origin, `lp_subscribe("messageReceived", …)`, and `lp_invoke_async` for `send` and `storeQuery`. The callback copies into a queue that the module thread drains |
| [`src/wallet/keystore_probe.nim`][m-ks] | Raw lp to `keystore_module`, origin `muster_module`: `caller_identity` and reads, and `request_approval` → `approval_status` / `fetch_result` / `ack_result` |
| [`src/wallet/tx_sender_lp.nim`][m-txs] | Raw lp to `tx_sender_module`: `prepare`, `send`, and `send_status` polled by a pump |
| [`src/crypto/platform_identity_lp.nim`][m-pid] | Raw lp to **`signer_manager_module`**, which signs Muster's identity requests inside an unlock the person granted. `signer_manager_module` is not in `dependencies` |
| [`ui/metadata.json`][m-uimeta] | `ui_qml` + `universal` + `codegen.rep`, no `backend`. Deps include `muster_module`, `keystore_module`, `tx_sender_module`, the RLN modules. `provides: coordinate.request`. `uses` includes `evm.signing.approve`, `evm.accounts.manage`, `packages.install`, `packages.show`, `monero.wallet.unlock`. Its builder is `4717b9af` ([ui/flake.nix][m-uiflake]) |

### 7.2 What 0.4.0's catalog breaks

By reading the manifests and sources:

- **The keystore path is never shown to a person.** Muster calls `keystore_module.request_approval` directly. evm_signer_ui 0.2.2 reads only the signer manager's queue, so the offer settles `expired_no_ack` after 60 s, and `evm.signing.approve` with a keystore handle is answered `bad_request` (§5, §6.5).
- **The `~0.1.0` ranges pin the old wallet line.** `keystore_module ~0.1.0`, `tx_sender_module ~0.1.0` and `eth_rpc_module ~0.1.0` exclude the catalog's 0.2.x. The 0.1.0 releases are still listed, so an install can resolve them. But only one copy of each name loads, and the current wallet apps need the 0.2 line: `eth_wallet_ui` 0.2.1 needs `tx_sender_module ~0.2.0`, and `tx_sender_module` 0.2.1 needs `signer_manager_module ~0.2.0`, which needs `keystore_module ~0.2.0`. So Muster and the current EVM wallet cannot be installed side by side.
- **`storage_module ~3.0.2` excludes the bundled 3.1.0**, which wins the newest-version scan. What liblogos does with an installed optional dependency outside its range is **unverified**.
- **`signer_manager_module` is undeclared.** It is not auto-loaded for Muster, and under `enforce` the call is refused.
- `delivery_module >=0.3.2` admits 0.4.0. Muster subscribes only to `messageReceived`, which is unchanged. delivery 0.4.0 now requires `rln_module`, while Muster's UI lists `liblogos_rln_module` and `liblogos_lez_rln_module`. Whether that matters to Muster is for [`../stacks/messaging.md`](../stacks/messaging.md).

### 7.3 Sketch: the official wallets as Muster's key backend

1. **`module/metadata.json`**: depend on `{"name":"signer_manager_module","version":"~0.2.0"}` for every signature, and move `tx_sender_module` and `eth_rpc_module` to `~0.2.0`. Keep `keystore_module` only if Muster still needs a keystore-only read; the manager's `accounts` and `roster` list every signer's accounts. Move `monero_wallet_backend` to `~0.2.0` and `storage_module` to `~3.1.0`.
2. **`module/flake.nix`**: pin `logos-signer-manager-module@8ed1bd953ef41e16d28b247d8c9e673267d79412`, `logos-evm-tx-sender-module@37629bbee2f5c27e3475807493df5fe23ec04193`, and the 0.2.0 `eth_rpc_module` from `registry.json`. Add `signer_manager_module = inputs.logos-signer-manager-module;` to `flakeInputs`. Whether these contracts parse with Muster's June LIDL frontend is **unverified** (§2).
3. **Client.** The manager's approval API is the keystore's, so `keystore_probe.nim` mostly changes its target: `lp_client_create("signer_manager_module", "muster_module", nil, nil)`. Or generate a typed client (§3), whose `…Async` twins suit Muster's pumps.
4. **Flow**, as Muster's keystore flow already is:
   - `request_approval(intent)` → `{ok, handle, receipt, state}`. Persist `{handle, receipt}`.
   - On the intents tick: `approval_status(handle, receipt)` → `offered`, `rendered`, `signing` or `settled`.
   - When settled as approved: `fetch_result` → `{ok, signed:[…]}`, then `ack_result`.
   - Also subscribe to `approval_settled` and `approval_progress` for a faster wake-up, but keep the polling (§4).
5. **Leg mapping** (intent `{address, purpose, legs}` for EVM, [specs §The intent][sm-intent]):

   | Muster signature | Leg | Why |
   |---|---|---|
   | Safe owner approval (`safeTxHash`, EIP-712) | `typed_data` | The manager computes the hash itself and renders every SafeTx field. Not `digest`, which shows the human an opaque hash |
   | EIP-155 transaction | `tx` with `chain_id` | Prefer `tx_sender_module.send` (next step) |
   | EIP-191 message | `message` | — |

6. **Broadcasting.** `tx_sender_module` is the one EVM sender with the one nonce ledger. Call `send` and let it ask the manager. Its claim line names `muster_module`. It returns a manager `handle`: escort it, then poll `send_status`. On `code: "locked"`, escort `wallets.unlock` first. Keep `request_approval` for non-transaction signatures (Safe owner signatures, EIP-712).
7. **UI flow.** The `muster_module` method returns the handle to the UI. Since 0.2.2 the signer app answers `evm.signing.approve` only through intents_module, so Muster's UI must move to builder 0.4.0 with `"backend": "module"`. On the person's click, Muster's UI backend asks intents_module for `evm.signing.approve {handle}` (§6.3). Basecamp brings `evm_signer_ui` forward, the person approves with the wallet's password or device, and Basecamp returns them to Muster. The module's pump picks up the result. A view's `logos.request` gets `timeout`. Do not route this through `muster_module` → intents_module either: a core module's request has no click behind it and would wait unseen (§6.1).
8. **Standalone testing.** Builder 0.4.0 has no logos-standalone-app. Run Muster in Basecamp's standalone mode with `evm_signer_ui`, `signer_manager_module` and `keystore_module` passed through `--modules-dir`, so that there is an approver. Signer 0.2.2 needs signer manager 0.2.2 (`~0.2.2`) ([`compatibility.md` §5](compatibility.md#5-lgx-packaging-and-installing-a-local-package)). Without `evm_signer_ui`, `request_approval` never settles.
9. **First test.** Call `signer_manager_module.caller_identity()` from `muster_module` inside Basecamp and expect `identity: "muster_module"`. Muster (protocol-0.2 glue) calling a protocol-0.9 module is proven for **delivery v0.3.0 in the standalone runner** (`scripts/ui-parity.sh` 8/8, 2026-10-01). Signer-manager attribution from a 0.2-generation caller is **unverified**, in standalone mode and in Basecamp.

### 7.4 Sketch: Monero

- **Go through `monero_wallet_backend`, not the core.** Depend on `{"name":"monero_wallet_backend","version":"~0.2.1"}`. Its 0.2.1 manifest pulls `monero_wallet_core_module ~0.2.1` and `monero_node_module ~0.2.0`.
- **Calls:**
  - Reads (open to any caller): `wallet_status`, `balances(account)`, `receive_info(account)`.
  - Spend: `prepare_send({address, amountXmr, accountIndex?})` returns `{ok, requestId}`, or `code: "waiting_for_tor"` until the wallet has moved to Tor. Since 0.2.1 the backend records you as the send's requester, so only you or an approver may `cancel_send` it. Poll `send_status(requestId)` until it reaches `previewed`.
  - The approver (`monero_wallet_ui_backend` since 0.2.1) runs `confirm_send`.
  - Events: `send_status_changed(request_id, state)`, `balance_changed`, `wallet_state_changed`.
- **Unlock.** The wallet must be open. Opening it is a custodian method (`open_wallet`), so your backend escorts the user with `monero.wallet.unlock {wallet}`. To have the person confirm your send, raise `monero.wallet.review_send {requestId}` from the same backend that prepared it, right away (a preview expires after 120 s), and `cancel_send` it if the answer is not `ok`. `failed` does not prove nothing was sent: ask `send_status` before preparing again. `monero.wallet.send {address, amount}` instead hands the person to the app's Send tab, filled in. Both are new in `monero_wallet_ui` 0.2.1 and answer only through intents_module (§6.4). Read from the source, not run.
- **Why not `monero_wallet_core_module` directly.**
  - It has no caller gate: any loaded module can create and commit transactions on the open wallet, which bypasses the backend's approver. Treat that as a platform gap, not a feature.
  - It holds one open wallet shared with the backend, so two drivers race each other.
  - Its Nim client does not compile as generated (`addr`).

---

[bc]: https://github.com/logos-co/logos-basecamp/tree/12e35064e0342d8be94341efe8768a4fcddb9f19
[int]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md
[int-limits]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L211-L226
[int-confirm]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L183-L209
[int-9]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L327-L355
[int-mod]: https://github.com/logos-co/logos-intents-module/tree/76b1901b9dd6d76991ba58c1bdae78708354a8b8
[int-mod-ask]: https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/README.md#L35-L117
[int-mod-present]: https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/README.md#L119-L169
[int-design]: https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/design.md
[int-design-call]: https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/design.md#L24-L33
[int-sec-req]: https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/security.md#L164-L194
[bc-policy]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L541-L565
[bc-restrict]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L103-L130
[bc-backend]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PluginLoader.cpp#L189-L235
[bc-loadpolicy]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/CoreModuleManager.cpp#L96-L142
[bc-coredeps]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PluginLoader.cpp#L253-L332
[bc-462]: https://github.com/logos-co/logos-basecamp/pull/462
[bc-472]: https://github.com/logos-co/logos-basecamp/pull/472
[bc-479]: https://github.com/logos-co/logos-basecamp/pull/479
[a6]: https://github.com/corpetty/logos-module-atlas/issues/6
[cfg]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md
[cfg-interface]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L88-L116
[cfg-codegen]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L117-L150
[cfg-conc]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L151-L213
[cfg-backend]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L251-L268
[cfg-deps]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L292-L329
[cfg-optdeps]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L330-L387
[cfg-platforms]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L724-L900
[parse]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/lib/parseMetadata.nix
[parse-overrides]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/lib/parseMetadata.nix#L306-L315
[parse-hostsvc]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/lib/parseMetadata.nix#L368-L415
[common-deps]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/lib/common.nix#L175-L205
[mk-nim]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/lib/mkLogosModule.nix#L665-L712
[mk-lidl]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/lib/mkLogosModule.nix#L970-L1000
[pr226]: https://github.com/logos-co/logos-module-builder/pull/226
[dep-gate]: https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/dependency_gate.h#L8-L24
[ll-gate]: https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/module_manager.cpp#L837-L898
[ll-derived]: https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/module_manager.cpp#L466-L504
[ll-loaddeps]: https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/logos_core.h#L72-L94
[lp-pin]: https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/flake.nix#L36-L59
[dl-resolve]: https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.h#L82-L101
[pmui-deliver]: https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/src/PackageManagerBackend.cpp#L215-L224
[pmui-approved]: https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/README.md#L62-L80
[lidl-readme]: https://github.com/logos-co/logos-lidl/blob/2043d8bf94c6bfee3781f96ad088e8c13ec36038/README.md
[lidl-optdeps]: https://github.com/logos-co/logos-lidl/commit/c0d9f9c
[lm]: https://github.com/logos-co/logos-module/blob/a6ac9bd1fd291df3d024898616e286096fb4048d/README.md
[lgx-readme]: https://github.com/logos-co/logos-package/blob/4bdd9041ebfbd06c2b22134afdcd27fce8a43f3c/README.md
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
[nim-ffi]: https://github.com/corpetty/logos-nim-sdk/blob/70c586e74acf33766a906b11e112ff103d0464eb/src/logos_sdk/ffi.nim
[nim-plugin]: https://github.com/corpetty/logos-nim-sdk/blob/70c586e74acf33766a906b11e112ff103d0464eb/src/logos_sdk/plugin.nim#L54-L176
[nim-readme]: https://github.com/corpetty/logos-nim-sdk/blob/70c586e74acf33766a906b11e112ff103d0464eb/README.md
[nim-gen-provider]: https://github.com/corpetty/logos-nim-sdk/blob/70c586e74acf33766a906b11e112ff103d0464eb/lidl-gen/gen.nim#L135-L185
[nim-gen-client]: https://github.com/corpetty/logos-nim-sdk/blob/70c586e74acf33766a906b11e112ff103d0464eb/lidl-gen/gen.nim#L258-L300
[nim-claude]: https://github.com/corpetty/logos-nim-sdk/blob/70c586e74acf33766a906b11e112ff103d0464eb/CLAUDE.md
[qml-call]: https://github.com/logos-co/logos-view-module-runtime/blob/9b8201cc0f516c3b836e2099e6ba2b001023932d/include/LogosQmlBridge.h#L153-L181
[qml-consumer]: https://github.com/logos-co/logos-view-module-runtime/blob/9b8201cc0f516c3b836e2099e6ba2b001023932d/include/LogosQmlBridge.h#L108-L135
[qml-events]: https://github.com/logos-co/logos-view-module-runtime/blob/9b8201cc0f516c3b836e2099e6ba2b001023932d/include/LogosQmlBridge.h#L294-L351
[qml-refusal]: https://github.com/logos-co/logos-view-module-runtime/blob/9b8201cc0f516c3b836e2099e6ba2b001023932d/src/LogosQmlBridge.cpp#L73-L99
[qml-deprecated]: https://github.com/logos-co/logos-view-module-runtime/blob/9b8201cc0f516c3b836e2099e6ba2b001023932d/src/LogosQmlBridge.cpp#L129-L144
[qml-timeout]: https://github.com/logos-co/logos-view-module-runtime/blob/9b8201cc0f516c3b836e2099e6ba2b001023932d/src/LogosQmlBridge.cpp#L459-L491
[abi-caller]: https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_module_impl.h#L192-L290
[abi-dispatch]: https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_module_impl.h#L61-L66
[lp-absent]: https://github.com/logos-co/logos-protocol/commit/0ec3cbef39d7eda31543a7c40f9e6fb1faee61a7
[cap-impl]: https://github.com/logos-co/logos-capability-module/blob/0edae0eed8f7475f8e48e0202388f968865b2736/src/capability_module_impl.cpp#L60-L168
[sm-purpose]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L3-L15
[sm-tiers]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L52-L92
[sm-api]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L96-L147
[sm-intent]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L194-L208
[sm-terms]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L348-L362
[sm-events]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L364-L375
[ks-tiers]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1483-L1518
[ks-tier-m]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1295-L1309
[ks-life]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1731-L1763
[esu-backend]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/src/evm_signer_ui_backend.cpp#L280-L415
[esu-intent]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/src/evm_signer_ui_backend.cpp#L1545-L1612
[esu-qml]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L340-L342
[sm-022-gate]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/gate.rs#L4-L11
[txs-send]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/rust-lib/src/glue.rs#L69-L79
[txs-caller]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/rust-lib/src/glue.rs#L460-L471
[txs-request]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/rust-lib/src/glue.rs#L1243-L1260
[xmrb-gate]: https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/gate.rs#L130-L172
[xmrb-send]: https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L105-L120
[xmrc-jobs]: https://github.com/logos-co/logos-monero-wallet-core-module/blob/b23632c79c40070df4516ca94f1c28e4f12b4d98/src/wallet_runtime.cpp#L332-L336
[xmrc-one]: https://github.com/logos-co/logos-monero-wallet-core-module/blob/b23632c79c40070df4516ca94f1c28e4f12b4d98/src/wallet_runtime.cpp#L622
[m]: https://github.com/corpetty/muster/tree/feeb09ae41575dba411f0a9be42255881c819d98
[m-meta]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/module/metadata.json#L11-L60
[m-flake]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/module/flake.nix#L24-L107
[m-flake-sed]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/module/flake.nix#L64-L86
[m-deliv]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/module/src/transport/delivery.nim#L155-L260
[m-deliv-cb]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/module/src/transport/delivery.nim#L95-L110
[m-ks]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/module/src/wallet/keystore_probe.nim#L44-L130
[m-txs]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/module/src/wallet/tx_sender_lp.nim#L1-L40
[m-pid]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/module/src/crypto/platform_identity_lp.nim#L1-L41
[m-uimeta]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/ui/metadata.json
[m-uiflake]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/ui/flake.nix#L25
