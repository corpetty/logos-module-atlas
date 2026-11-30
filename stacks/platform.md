# Stack: Platform modules (bundled in Basecamp 0.3.2) + catalog utilities + shared Tor

**Pinned at:** Basecamp 0.3.2 (`f2fae63`); accounts_ui 0.4.0 (`07ec432`), capability_module 1.0.0 (`1a1b8b5`), modules_state 0.1.0 (`c70da49`), openmetrics 0.1.2 (`802012a`), package_downloader 1.0.0 (`7b0ca8b`), package_manager 1.0.0 (`4c5fa07`), package_manager_ui 1.0.0 (`8b67bf0`), tor_module 0.2.0 (`8a2ff25`), tor_ui 0.2.0 (`c1b65f3`).

What every Logos module runs next to. Basecamp 0.3.2 (tag `0.3.2` = `f2fae63`, 2026-10-06) bakes six
modules into the app image; this doc covers five of them, three catalog utilities, and the shared
Tor the wallets route through (two catalog packages). The sixth bundled module,
`storage_module` (also in the catalog), is covered in `stacks/storage.md`.

- **package_manager** installs/uninstalls `.lgx` files locally and scans what is installed.
- **package_downloader** federates catalogs (`logos-repo.json` → `index.json`), resolves
  dependencies, downloads and verifies `.lgx` files (HTTPS or Logos Storage). Since `7b0ca8b` it
  does nothing until a consumer calls `start()`.
- **capability_module** mints the per-(caller, target) tokens every inter-module call needs and
  holds the optional access policy.
- **modules_state** is the read-only, subscribable registry of module lifecycle state, fed by liblogos.
- **package_manager_ui** is the "Package Manager" app; it provides the `packages.show` /
  `packages.install` intents.
- Catalog utilities: **openmetrics** (Prometheus scrape endpoint), **accounts_ui** (AccountLog
  identity app with its own key vault, publishing to an account registry on LEZ, optionally through
  an account relay), **json_rpc_bridge** (submodule only — not published).
- Shared Tor (catalog, **not bundled**): **tor_module** runs Arti, the Tor Project's Rust Tor,
  in-process for every module that wants Tor; **tor_ui** is the "Tor" app that manages it. See
  [Shared Tor](#shared-tor-tor_module-and-tor_ui).

Revs: bundled modules from Basecamp's 0.3.2 `flake.lock`; catalog modules from `registry.json`.
accounts_ui, tor_module and tor_ui were read at their pins against the 2026-11-30 index (all three
published 2026-11-28); the rest of this doc matches the 2026-10-14 index. Libraries followed, as Basecamp 0.3.2 locks them:
`logos-package-downloader@a539fbb` (lgpd, inside `package_downloader`),
`logos-package-manager@4771a64` (lgpm, inside liblogos and `package_manager`),
`logos-liblogos@00f19ef`, `logos-protocol@9d59f5d` (liblogos's).

## Modules

| module | type | role | holds keys? | depends on | version / rev |
|---|---|---|---|---|---|
| `package_manager` | core | local install, scan, dependency walks, gated uninstall/upgrade/install, signature policy + keyring | trusted *public* signer keys (keyring dir) | — | 1.0.0, bundled `logos-package-manager-module@4c5fa07` |
| `package_downloader` | core (`concurrency: multi`) | repositories, merged catalog, resolve, verified download; idle until `start()` | no | optional: `storage_module`, `modules_state` | 1.0.0, bundled `logos-package-downloader-module@7b0ca8b` |
| `capability_module` | core | token broker; access-policy store | per-module auth tokens (via host services) | — | 1.0.0, bundled `logos-capability-module@1a1b8b5` |
| `modules_state` | core (`concurrency: single`) | lifecycle registry + `module_state_changed` | no | — | 0.1.0, bundled `logos-modules-state-module@c70da49` |
| `package_manager_ui` | ui_qml | Package Manager app | no | `package_manager`, `package_downloader` | 1.0.0, bundled `logos-package-manager-ui@8b67bf0` |
| `openmetrics` | core | OpenMetrics `/metrics` HTTP endpoint scraping listed modules | no | interface dep `metrics_source` | catalog 0.1.2 (`openmetrics-module@802012a`) |
| `accounts_ui` | ui_qml | create/import/observe Logos accounts, publish AccountLogs to the LEZ account registry, directly or through an account relay | **yes**: scrypt-sealed vault, one file per account; the relay token in a 0600 settings file | `lez_core`, `libp2p_module` (unversioned) | catalog 0.4.0 (`logos-accounts-ui@07ec432`) |
| `json_rpc_bridge` | core | JSON-RPC 2.0 over HTTP/WS into chosen modules | no (optional bearer secret) | — | **not in index**; submodule `logos-json-rpc-bridge@c8135ec` (metadata 0.1.0) |
| `tor_module` | core (rust cdylib, `concurrency: single`) | Arti in-process: HTTP(S) requests over IPC per caller, SOCKS port on loopback | no (Arti's guard state and directory cache only) | — | catalog 0.2.0 (`logos-tor-module@8a2ff25`) |
| `tor_ui` | ui_qml | the Tor app: status, apps using Tor, traffic, Reconnect, Forget Tor's data, SOCKS port, log; provides `tor.manage` (handoff) | no | `tor_module ~0.2.0` | catalog 0.2.0 (`logos-tor-ui@c1b65f3`) |

Bundled list: [flake.nix#L221-L240](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/flake.nix#L221-L240)
(dev builds use the `installDev` bundler, release builds `installPortable`).

## Where things live (Basecamp 0.3.2)

| path | contents | source |
|---|---|---|
| `<app>/../modules`, `<app>/../plugins` | **embedded** (read-only) core modules / UI plugins — the bundled six | [LogosBasecampPaths.h#L83-L95](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/utils/LogosBasecampPaths.h#L83-L95) |
| `<base>/modules`, `<base>/plugins` | **user**-installed packages | [L52-L62](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/utils/LogosBasecampPaths.h#L52-L62) |
| `<base>/module_data/<module>/<instanceId>/` | each module's `instancePersistencePath()` (e.g. `repositories.json`, `lez_core` wallet files) | [app/main.cpp#L360-L361](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/main.cpp#L360-L361) |
| `<base>/logs/`, `<base>/config.yaml` | session logs (module hosts' stderr included) | README |

`<base>` = Qt `AppDataLocation` (Linux `~/.local/share/Logos/LogosBasecamp`, macOS
`~/Library/Application Support/Logos/LogosBasecamp`), with `Dev` appended for non-portable
builds; `LOGOS_USER_DIR` / `--user-dir` override ([L40-L50](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/utils/LogosBasecampPaths.h#L40-L50)).
Basecamp points `package_manager` at these four directories on startup
([PackageCoordinator.cpp#L121-L124](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/PackageCoordinator.cpp#L121-L124)).

```mermaid
flowchart TB
  subgraph Host["Basecamp process (liblogos + shell)"]
    CORE["liblogos core<br/>module_manager"]
    SHELL["PackageCoordinator<br/>+ IntentBroker"]
  end
  CORE -->|"loads first, grants host services"| CAP["capability_module"]
  CORE -->|"snapshot + note_transition"| MS["modules_state"]
  CORE -->|"registerRestriction (enforce mode only)"| CAP
  ANY["any module"] -->|"requestModule (automatic in SDK)"| CAP
  CAP -->|"push token"| TGT["target module"]
  PMU["package_manager_ui"] -->|"start / getCatalog / resolve / download"| PD["package_downloader"]
  PMU -->|"installPlugin / request*"| PM["package_manager"]
  PMU -.->|"intents basecamp.packages.confirm_*"| SHELL
  SHELL -->|"dirs, events, ack/confirm"| PM
  SHELL -->|"start() once loaded"| PD
  PD -->|"HTTPS"| GH[("logos-repo.json<br/>index.json<br/>.lgx releases")]
  PD -->|"logos:network:cid"| ST["storage_module"]
  PD -->|"is_ready(storage_module)"| MS
  MS -.->|"module_state_changed"| ANY
```

---

## Catalog / repository model

**Identity card** — a repository *is* the URL of its `logos-repo.json`:
`{schemaVersion, name, displayName, description, homepage, indexUrl, trustedSigners[], includesUrl?}`.
The default catalog's card ([logos-repo.json](https://github.com/logos-co/logos-modules-release/blob/3ba43d6ebeba32799e82bf728c590a775c5baf91/logos-repo.json#L1-L9)):
name `logos-modules-official`, `indexUrl`
`https://github.com/logos-co/logos-modules-release/releases/download/index/index.json`,
**`trustedSigners: []`**.

**Default repo URL is compiled into lgpd** (the library inside `package_downloader`):
`https://raw.githubusercontent.com/logos-co/logos-modules-release/refs/heads/main/logos-repo.json`
([package_downloader_lib.cpp#L58-L59](https://github.com/logos-co/logos-package-downloader/blob/a539fbb6b91b2e76fa10a5364bb4d776ac8b3924/src/package_downloader_lib.cpp#L58-L59)).
It is always present unless the user disables (`defaultDisabled`) or removes (`defaultRemoved`) it,
and is never written to the config ([spec.md#L77-L124](https://github.com/logos-co/logos-package-downloader/blob/a539fbb6b91b2e76fa10a5364bb4d776ac8b3924/docs/spec.md#L77-L124)).

**Index** (`index.json`, schemaVersion 2): `{schemaVersion, repositoryName, generatedAt,
packages: [{name, versions: [...]}]}`; each version is `{releasedAt, publisherRef, url, urls[],
size, sha256, rootHash, manifest, icon?, signature?}`. `manifest` is the package's
`manifest.json` (`name, version, type, category, main{variant: file}, dependencies, hashes{root,
variants, variants/<v>}, manifestVersion, view?, provides?…`). `urls` may add
`logos:<network>:<cid>` (40 of 128 versions in the 2026-10-14 snapshot, all on network `logos.dev`,
23 of them also on `logos.test`). **No version in the snapshot carries a signature.**

**Publishing pipeline** (`logos-co/logos-modules-release`): each module is a git submodule; a
per-module `workflow_dispatch` builds every variant, packs `.lgx`, and creates one GitHub release
`<name>-v<version>` holding the `.lgx` and a `sidecar.json` (`builtVariants`, `missingVariants`,
`manifest`, optional `cid`/`networks`). Name and version come from the submodule's
`metadata.json` at whatever commit the submodule pointer holds *when the workflow runs*. The rolling
`index` release is regenerated on a `rebuild-index` dispatch and every 6 h
([rebuild-index.yml#L11-L24](https://github.com/logos-co/logos-modules-release/blob/3ba43d6ebeba32799e82bf728c590a775c5baf91/.github/workflows/rebuild-index.yml#L11-L24)).
The index appears to list every release that exists (the 2026-10-14 snapshot still carries
`blockchain_module` 0.0.999); a version disappears only if its GitHub release is deleted.

**Merging** ([spec.md#L125-L272](https://github.com/logos-co/logos-package-downloader/blob/a539fbb6b91b2e76fa10a5364bb4d776ac8b3924/docs/spec.md#L125-L272)):
per-repo failures are recorded as `resolveError` and skipped; `includesUrl` lets a catalog draw
from others (depth ≤ 4, ≤ 32 catalogs, cycle-checked); merging happens within a configured repo,
never across two; versions sort newest-first by SemVer.

**Download source** — `any` (Logos Storage first, then HTTPS; default), `logos`, or `http`;
persisted with the repositories. Once a consumer has called `package_downloader.start()` and
`storage_module` reports ready (via `modules_state.is_ready`), `package_downloader` itself runs
`loadConfigOrDefault → init → start` on it ([storage_fetcher_factory.cpp#L89-L160](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/storage_fetcher_factory.cpp#L89-L160), [impl.cpp#L249-L305](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.cpp#L249-L305), [L338-L360](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.cpp#L338-L360)).
`stop()` cancels downloads in flight and lets go of the node without stopping it. Basecamp 0.3.2
calls `start()` as soon as `package_downloader` is loaded, so the node comes up at launch, and
again before any operation after a reload ([PackageCoordinator.cpp#L225-L268](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/PackageCoordinator.cpp#L225-L268), [#474](https://github.com/logos-co/logos-basecamp/pull/474)).

## Install & variant model

1. **Resolve** — `resolveDependencies(depsJson, installedJson)` returns install-ordered
   `{name, version, rootHash, repositoryUrl, url, topLevel}`; an `{error, name}` entry stops the plan.
   Ranges: npm/Cargo subset (`^`, `~`, comparators, `x`, `||`) — [spec.md#L325-L391](https://github.com/logos-co/logos-package-downloader/blob/a539fbb6b91b2e76fa10a5364bb4d776ac8b3924/docs/spec.md#L325-L391).
   Transitive deps already satisfied on disk are omitted; top-level ones never are. Optional
   dependencies come back as offers; since lgpd `a539fbb` an installed optional that no catalog
   lists (an embedded module) is offered as `installedOnly` instead of an error
   ([package_downloader_lib.cpp#L2737-L2750](https://github.com/logos-co/logos-package-downloader/blob/a539fbb6b91b2e76fa10a5364bb4d776ac8b3924/src/package_downloader_lib.cpp#L2737-L2750)).
2. **Download + verify** — structure, `rootHash` vs the file's manifest root, manifest fields
   (`name, version, main, dependencies, type`), and signer DID *if advertised*. A facet with nothing
   advertised is skipped. Trust in the signer is **not** checked here
   ([spec.md#L274-L323](https://github.com/logos-co/logos-package-downloader/blob/a539fbb6b91b2e76fa10a5364bb4d776ac8b3924/docs/spec.md#L274-L323)).
3. **Install** — `package_manager.installPlugin(path, skipIfNotNewer, source)` extracts the variant
   matching this build, applies the signature policy (`warn` by default: unsigned installs with a
   warning; Basecamp 0.3.2 sets no policy), writes to the *user* dir, emits
   `corePluginFileInstalled` / `uiPluginFileInstalled` ([cpp#L223-L263](https://github.com/logos-co/logos-package-manager-module/blob/4c5fa074489f1977f57d6ae0b0538b379c4428d4/src/package_manager_impl.cpp#L223-L263)).
   Basecamp reacts by rescanning; the module still has to be **loaded** before anyone can call it
   (see [Module lifecycle in Basecamp](#module-lifecycle-in-basecamp)).

**Variants.** Package variant keys: `darwin-arm64`, `linux-amd64`, `linux-arm64`,
`windows-x86_64` (+ per-variant `main`). A **dev** build of lgpm/liblogos accepts only
`<host>-dev`; a **portable** build accepts only `<host>`
([package_manager_lib.cpp#L1438-L1460](https://github.com/logos-co/logos-package-manager/blob/4771a648952c8e3b991ed800ba551c6d72d6650b/src/package_manager_lib.cpp#L1438-L1460)).
Catalog releases are portable. Consequence: a `nix build` (dev) Basecamp cannot install catalog
packages ("Package does not contain variant for platform: linux-amd64-dev"); use a release/AppImage
build or `nix build .#lgx` locally for dev builds.

**Embedded vs user.** Embedded packages cannot be uninstalled. Upgrading one installs the new
version into the user dir. Scans keep the **newest version** of each name, and the user copy on a
tie (lgpm `4771a64`, in both liblogos and `package_manager` since Basecamp 0.3.2,
[#479](https://github.com/logos-co/logos-basecamp/pull/479);
[package_manager_lib.cpp#L742-L744](https://github.com/logos-co/logos-package-manager/blob/4771a648952c8e3b991ed800ba551c6d72d6650b/src/package_manager_lib.cpp#L742-L744), [L806-L809](https://github.com/logos-co/logos-package-manager/blob/4771a648952c8e3b991ed800ba551c6d72d6650b/src/package_manager_lib.cpp#L806-L809)).
Under 0.3.1 the user copy always won, so an older user copy could shadow a newer embedded one
after an app upgrade.

**Gated flows** (GUI only — [package_manager_impl.h#L101-L166](https://github.com/logos-co/logos-package-manager-module/blob/4c5fa074489f1977f57d6ae0b0538b379c4428d4/src/package_manager_impl.h#L101-L166)):
`requestUninstall(name)` / `requestUpgrade(name, tag, mode 0|1|2, depChanges)` /
`requestInstall(name, tag, repoUrl, depChanges)` / `requestMultiUninstall([names])` → emit
`before*`; a listener must call `ackPendingAction(name)` within **3 s** or the module emits
`*Cancelled`. Then `confirm*` / `cancel*`. One pending action globally. Basecamp is that listener
and draws the dialog when PMU raises the `basecamp.packages.confirm_*` intents.
`resetPendingAction()` clears a stale one. Since Basecamp 0.3.1 the install dialog also lists the
subject's optional packages; available ones start **checked** (for a package not yet installed), so a
default Basecamp install installs them too ([#452](https://github.com/logos-co/logos-basecamp/pull/452);
[OptionalDependencyPreview.h#L215-L220](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/OptionalDependencyPreview.h#L215-L220),
[PackageCoordinator.cpp#L2129-L2131](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/PackageCoordinator.cpp#L2129-L2131)).
Installing `monero_wallet_backend` this way took 4 packages and about 51 s, `monerod_module`
included (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6))).
`logosctl package install` does not install optionals.

---

## Capability / permission model

**Tokens.** Every module-to-module call carries a per-(caller, target) token. The SDK fetches one
automatically on the first call: `lp_client_create` "dials `capability_module` transparently the
first time a target requires a token" ([logos_protocol.h#L427-L447](https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_protocol.h#L427-L447)).
`capability_module.requestModule(fromModuleName, moduleName)`:
identity is the RPC caller document (`logos::currentCaller()`; host → `"core"`), **not** the
`fromModuleName` argument, which is ignored; refuses unnamed callers, unknown targets, policy
denials and unreachable targets (returns `""`); mints a UUID and pushes it to the target with a
3 s timeout ([capability_module_impl.cpp#L60-L167](https://github.com/logos-co/logos-capability-module/blob/1a1b8b5a1167931afbf41ebaafbe76034e6357a0/src/capability_module_impl.cpp#L60-L167)).
Its two privileges come from `"host_services": ["token_registry", "token_delivery"]`, granted by the
host to this module alone ([metadata.json#L33-L36](https://github.com/logos-co/logos-capability-module/blob/1a1b8b5a1167931afbf41ebaafbe76034e6357a0/metadata.json#L33-L36)).
A token proves *who* is calling; it is not a permission.

**Access policy.** `registerRestriction(authToken, targetModule, allowedCallers)` is accepted only
with the core or capability_module token ([cpp#L169-L204](https://github.com/logos-co/logos-capability-module/blob/1a1b8b5a1167931afbf41ebaafbe76034e6357a0/src/capability_module_impl.cpp#L169-L204)).
A target with no registered restriction is **unrestricted** (fail-open, `TODO(access-policy)` at
[cpp#L117-L130](https://github.com/logos-co/logos-capability-module/blob/1a1b8b5a1167931afbf41ebaafbe76034e6357a0/src/capability_module_impl.cpp#L117-L130)).
liblogos registers restrictions only when given a policy with `"mode": "enforce"`; it then derives,
per loaded target, the allowed callers = the target's loaded dependents, optional dependents
included, + `core` + `core_service`
([liblogos README#L173-L216](https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/README.md#L173-L216)).
Since liblogos `00f19ef` a dependent that is still loading counts too, and its token is registered
with `capability_module` before the child receives it, so a call from its own initializer is not
refused ([module_manager.cpp#L466-L504](https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/module_manager.cpp#L466-L504), [L961-L967](https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/module_manager.cpp#L961-L967)).

- **Basecamp 0.3.2 default: no policy → any loaded module may call any other**
  ([main.cpp#L363-L389](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/main.cpp#L363-L389)).
- Opt in: `--access-policy enforce`, a JSON file path, or inline JSON; or env `LOGOS_ACCESS_POLICY`.
  `restrictions.<target>.allowedCallers` replaces the derived list. `ui_qml` apps are not tracked as
  dependents, so under `enforce` they are denied their own backends unless listed
  ([README#L212-L264](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/README.md#L212-L264)).
- `capability_module`, `core`, `core_service` are never restricted as targets.
- The `capabilities` array in `metadata.json` (e.g. `["plugin_installation"]`) is descriptive: no
  enforcement of it was found in liblogos@00f19ef or Basecamp 0.3.2.

**Ungated, high-impact methods** reachable by any loaded module under the default:
`package_manager.installPlugin` (installs code), `uninstallPackage`, `setSignaturePolicy("none")`,
`addTrustedKey`, `setUser*Directory`; `package_downloader.addRepository`, `setDownloadSource`.
The gated `request*` flow is a UI convention, not a security boundary. `tor_module` is the
exception among these modules: it checks its caller itself (see [Shared Tor](#shared-tor-tor_module-and-tor_ui)).

**App-to-app intents** are a separate, Basecamp-owned mechanism for `ui_qml` apps
(`provides` / `uses` in `metadata.json`; see the Basecamp repo's `docs/app-to-app-intents.md`). A
request must be declared in the caller's `uses` as **objects** (`[{"intent": "packages.install"}]`;
a bare string array is silently ignored). PMU provides `packages.show` and `packages.install`
(both `handoff: true`; the handler reads `params.name`, [PackageManager.qml#L328](https://github.com/logos-co/logos-package-manager-ui/blob/8b67bf0213596e021d441e5d1d43f857142003b6/src/qml/PackageManager.qml#L328)), answered "on arrival" — install success means "the
confirmation gate is up", not "installed" ([PackageRevealRequest.qml#L33-L46](https://github.com/logos-co/logos-package-manager-ui/blob/8b67bf0213596e021d441e5d1d43f857142003b6/src/qml/Panels/PackageRevealRequest.qml#L33-L46)).
If the package's row does not turn up within 8 s the answer is `failed`
([L11](https://github.com/logos-co/logos-package-manager-ui/blob/8b67bf0213596e021d441e5d1d43f857142003b6/src/qml/Panels/PackageRevealRequest.qml#L11), [L69-L73](https://github.com/logos-co/logos-package-manager-ui/blob/8b67bf0213596e021d441e5d1d43f857142003b6/src/qml/Panels/PackageRevealRequest.qml#L69-L73));
`packages.show` still brings Package Manager forward, on an empty search (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6))).
Before every request Basecamp asks "Use this app? <caller> wants to packages.install", even with a
single provider ([IntentBroker.cpp#L265-L277](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/IntentBroker.cpp#L265-L277),
[IntentChooserDialog.qml#L105-L106](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/src/Basecamp/Shell/IntentChooserDialog.qml#L105-L106)); a Cancel there reaches the caller as `cancelled`
([IntentBroker.cpp#L384-L395](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/IntentBroker.cpp#L384-L395)). It does not remember the answer (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6))).

---

## Module lifecycle events — `modules_state`

Contract ([modules_state_impl.h#L80-L200](https://github.com/logos-co/logos-modules-state-module/blob/c70da49aa56e48f867d50b9ff58679749f09dbcf/src/modules_state_impl.h#L80-L200)):

```
ModuleRecord  { module, instance?, pid?, state, reason?, path, type, version,
                dependencies: [tstr], dependents: [tstr], loadedAt: int, seq: uint }
ModuleListing { modules: [ModuleRecord], partial: bool, seq: uint }
list_modules() -> ModuleListing        module_record(module) -> ?ModuleRecord   is_ready(module) -> bool
event module_state_changed(module, instance?, pid?, old_state, new_state, reason?, seq)
```

- Record states: `unloaded`, `loading`, `loaded`, `ready`, `stopping`, `error`. Event-only:
  `absent` (discovery `absent→unloaded`, prune `unloaded→absent`). Consumers **must** treat an
  unknown state as "not loaded".
- `ready` = loaded **and** published its object. It does not mean *your* call will succeed (token
  handshake is per caller); `is_ready` turns true a few hundred ms early for that purpose.
- Replay rule: a transition applies iff its `seq` beats the stored one; `apply_snapshot` merges per
  record. `partial: true` until a snapshot arrives.
- Ingest (`note_transition`, `apply_snapshot`) accepts only `currentCaller().isHost()`.
- `instance` is stable across reloads; a changed `pid` is what tells you a module restarted.
- **Fed at Basecamp's liblogos pin**: liblogos auto-loads `modules_state` if installed, pushes a
  snapshot when it publishes, then every transition, including `ready`
  ([module_manager.cpp#L559-L576](https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/module_manager.cpp#L559-L576), [L1305-L1332](https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/module_manager.cpp#L1305-L1332)). The module's README ("nothing feeds this module", "`ready` is not reachable") is still stale at `c70da49`.
- Subscribe through the generated wrapper or `lp_subscribe` (both hold the subscription until the
  module publishes). A hand-rolled `requestObject` + `onEvent` fails if `modules_state` has not
  published yet. Events emitted before your subscription arms are not replayed — read
  `list_modules()` after subscribing.

**What it reports through a module's lifecycle** (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6))):

| moment | what `modules_state` reports |
|---|---|
| the host doesn't know the core module (not installed) | `module_record` returns `null` |
| after install | `unloaded` |
| on load | `loading → loaded → ready`; `ready` came 0.33–0.53 s after the load started |
| on unload | `stopping → unloaded` |
| a failed load | `error`, with a `reason` |

- For a module installed during the current session, `path`, `version`, `type`, `dependencies` and
  `dependents` are empty and `loadedAt` is 0 until a daemon restart. Grade on `state` only.
- `ui_qml` packages always read `null`; ask `package_manager.getInstalledUiPlugins()` instead.
- A dependent can read `ready` while one of its hard dependencies is in `error`.

## Module lifecycle in Basecamp

**Loading a module also loads its *installed* optional dependencies.** Basecamp's
`CoreModuleManager::loadModule` asks for `LoadPolicy::RequiredAndOptional`
([CoreModuleManager.cpp#L92-L98](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/CoreModuleManager.cpp#L92-L98),
[ICoreRuntime.h#L22-L26](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/interfaces/ICoreRuntime.h#L22-L26)), and opening a
`ui_qml` app runs `PluginLoader::loadCoreDependencies`: its required core dependencies, then its
installed optional ones ([PluginLoader.cpp#L137-L222](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/PluginLoader.cpp#L137-L222)).
An optional dependency never fails the load. Whether one is installed in the first place depends on
the installer: Basecamp's dialog ticks them by default (see Gated flows), `logosctl package install`
does not install them.

**Nothing loads a core module after it is installed:**
- not the install: `PackageCoordinator`'s `corePluginFileInstalled` handler only rescans
  ([PackageCoordinator.cpp#L126-L136](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/PackageCoordinator.cpp#L126-L136));
- not a Basecamp restart: startup loads its five defaults. liblogos loads `capability_module` and
  `modules_state`; Basecamp loads `package_manager` and `package_downloader` with their installed
  optionals, which brings in `storage_module`
  ([main.cpp#L416-L433](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/main.cpp#L416-L433));
- not a call to it (below).

Basecamp loads core modules when a `ui_qml` app that depends on them opens, required then installed
optional ones. Closing the app leaves them loaded (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6))). The Modules tab
has a manual load, which uses the same policy
([UIPluginManager.cpp#L553-L582](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/app/UIPluginManager.cpp#L553-L582)).

**Calling an installed but unloaded module** (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6))): a module-to-module
`lp` call blocks for the caller's timeout, then fails with `object_unavailable` (19.97 s at the
default, 1.47 s under a 1.5 s budget). `logosctl call` fails fast instead, with `MODULE_NOT_LOADED`
(0.04 s), because the daemon checks first. `lp_get_methods` takes no deadline; in a standalone runner
it blocked about 20 s. logos-protocol `0ec3cbe`, which liblogos's pin `9d59f5d` includes, makes a
blocking acquire for a target nothing listens for give up after 1 s
([commit](https://github.com/logos-co/logos-protocol/commit/0ec3cbef39d7eda31543a7c40f9e6fb1faee61a7)); which protocol build the
measured caller linked was not recorded, so whether a module built against it fails sooner is
**unverified**. Check `modules_state.is_ready` first. `guides/calling-official-modules.md` covers
this in depth.

---

## Per-module API reference

**package_manager** ([package_manager_impl.h](https://github.com/logos-co/logos-package-manager-module/blob/4c5fa074489f1977f57d6ae0b0538b379c4428d4/src/package_manager_impl.h#L15-L201)) — returns `LogosMap`/`LogosList` JSON:
`installPlugin(path, skipIfNotNewer, source?)` → `{name, path, isCoreModule, signatureStatus,
signer*?, error?}` (success = no `error`); `inspectPackage(lgxPath)` → `{name, version, type,
rootHash, signatureStatus, isAlreadyInstalled, installedVersion?, installedDependents?, variants}`;
`uninstallPackage(name)` → `{success, error?, removedFiles?}`; `getInstalledPackages()` /
`getInstalledModules()` / `getInstalledUiPlugins()` → manifest fields + `installDir`,
`mainFilePath`, `installType: "embedded"|"user"`; `resolveDependencies|Dependents(name, recursive)`
(trees), `resolveFlatDependencies|Dependents(name, recursive)` (lists); `getValidVariants()`;
`setSignaturePolicy("none"|"warn"|"require")`, `setKeyringDirectory`, `verifyPackage`,
`add/remove/listTrustedKeys`; gated flow above. Events: `corePluginFileInstalled(path)`,
`uiPluginFileInstalled(path)` (path may be a directory for QML-only packages — rescan instead of
loading it), `corePluginUninstalled(name)`, `uiPluginUninstalled(name)`, `beforeUninstall|Upgrade|
Install|MultiUninstall(payloadJson)`, `*Cancelled(payloadJson)`, `upgradeUninstallDone`,
`installApproved({name, releaseTag, repositoryUrl})`.

**package_downloader** ([package_downloader_impl.h#L27-L157](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.h#L27-L157)):
`start()` / `stop()` → `{success, error?}`, `getState()` → `"stopped"|"running"`. **Call `start()`
once before anything else** (new at `7b0ca8b`): until then every other method is refused with
`the downloader is not started: call start() first` and the list getters answer empty. It is
idempotent; Basecamp and PMU both call it
([impl.h#L85-L94](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.h#L85-L94)).
`addRepository(url)`, `removeRepository(url)`, `setRepositoryEnabled(url, bool)` →
`{success, error?}`; `listRepositories()` → `[{url, enabled, isDefault, name, displayName,
description, homepage, indexUrl, trustedSignerDids[], resolveError}]`; `refreshCatalog()`;
`getCatalog()` / `getCatalogForRepo(urlOrName)` → `[{repositoryUrl, repositoryName,
originRepository*, name, type, category, author, description, icon, versions[]}]` (versions carry
`sourceAvailable`/`sourceUnavailableReason`); `getDownloadSource()` / `setDownloadSource(any|logos|http)`;
`downloadPinned(repo, name, version, rootHash)` → `{name, path, source?, error?}` (empty = any);
`resolveDependencies(depsJson, installedJson)`; `downloadResolvedDependencies(depsJson,
installedJson)` → `[{name, path, error?}]`. Events: `catalogChanged()` (also when a refresh, or a call that read a
previously failed index, changed the catalog), `downloadProgress(name, received, total)` (`total` 0 =
unknown), `downloadDone(name, source)`, `stateChanged(state)`.
Downloaded files go to the system temp dir (the module passes an empty output dir,
[impl.cpp#L102-L104](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.cpp#L102-L104)). Repo config: `<instance>/repositories.json`, read by `start()`
([impl.cpp#L263-L267](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.cpp#L263-L267)).

**capability_module**: `requestModule(from, target) -> tstr`, `registerRestriction(token, target,
[callers]) -> bool`. No events. The committed `src/capability_module.lidl` is dead (contract is
generated from the header).

**package_manager_ui**: no callable API for other modules (UI plugin); reach it via intents
`packages.show` / `packages.install` ([metadata.json#L16-L31](https://github.com/logos-co/logos-package-manager-ui/blob/8b67bf0213596e021d441e5d1d43f857142003b6/metadata.json#L16-L31)).
It previews transitive changes before any download and owns the "install with dependencies" prompt.
It calls `package_downloader.start()` once both modules are connected, before its first catalog load
([PackageManagerBackend.cpp#L198-L213](https://github.com/logos-co/logos-package-manager-ui/blob/8b67bf0213596e021d441e5d1d43f857142003b6/src/PackageManagerBackend.cpp#L198-L213)).

**openmetrics** ([openmetrics_impl.h#L36-L67](https://github.com/logos-co/openmetrics-module/blob/802012aabbc63e24755251e0b1419769dda68715/src/openmetrics_impl.h#L36-L67)):
`start(configJson) -> int` (1 ok), config `{"port": 9090, "modules": ["name" | {"name", "format":
"data"|"text"}]}`; `stop()`, `getInfo()`, `scrape()`. To be scraped, a module implements
`LogosMap collectMetrics()` → `{"metrics": [{name, type, help, value, labels?}]}` or
`std::string collectOpenMetricsText()` ([metrics_source.h#L20-L34](https://github.com/logos-co/openmetrics-module/blob/802012aabbc63e24755251e0b1419769dda68715/interfaces/metrics_source.h#L20-L34)).
It only scrapes modules named in `start`; no discovery. The HTTP daemon is started without a bind
address, i.e. on all interfaces, unauthenticated ([openmetrics_impl.cpp#L94-L98](https://github.com/logos-co/openmetrics-module/blob/802012aabbc63e24755251e0b1419769dda68715/src/openmetrics_impl.cpp#L94-L98)).

**accounts_ui** (0.4.0, published 2026-11-28): a `ui_qml` app with its Rust core
(`logos_account_core`) linked into the UI plugin; no core module, no `provides`, so other modules
cannot call it. Keys live in `module_data/accounts_ui/vault`, one scrypt-sealed file per account
(`LOGOS_ACCOUNTS_VAULT_DIR` overrides).
- **Where logs go (changed in 0.4.0).** AccountLogs now live in the account registry program on the
  Logos Execution Zone ([account-registry-lez](https://github.com/logos-messaging/account-registry-lez),
  client `v0.4.0`), one log per address, read from the LEZ sequencer `https://testnet.lez.logos.co`
  and verified before display; the default registry program is
  `CHqXMsqG3sgrwzN5Ago1e8AZSR7NKA4kpwk3dZeJPs6A` on LEZ v0.4
  ([store.rs#L34-L39](https://github.com/logos-co/logos-accounts-ui/blob/07ec432af65b02c74411a86b292f3c80520dccfd/rust-core/src/store.rs#L34-L39)).
  `LOGOS_ACCOUNTS_SEQUENCER_URL` / `LOGOS_ACCOUNTS_REGISTRY_PROGRAM` override, `memory` selects an
  in-process store, and `LOGOS_ACCOUNTS_STORE_URL` still publishes to chat-store's `/v1/account`
  (0.3.0's only store) instead. The registry accepts a log only where it extends the one it holds,
  caps one at 32 KiB, and a published log is permanent.
- **Who pays.** A publish is an LEZ `Append` transaction with a fee. Either an **account relay**
  publishes and pays (the default when one is set), or the app submits it through `lez_core`
  (`send_generic_public_transaction`), paying from the first public account in the LEZ wallet that
  holds the 80,000,000 units a write reserves, or from `LOGOS_ACCOUNTS_LEZ_PAYER` /
  `LOGOS_ACCOUNTS_LEZ_PAYER_KEY` ([AccountsBackend.cpp#L317-L373](https://github.com/logos-co/logos-accounts-ui/blob/07ec432af65b02c74411a86b292f3c80520dccfd/src/AccountsBackend.cpp#L317-L373)).
  The README says the catalog's LEZ Wallet module still speaks LEZ v0.3, which a v0.4 sequencer
  refuses, so until it moves the wallet path does not work against the public testnet; use a
  relay or the payer key (upstream's statement, not tested here).
- **Account relay (new).** The relay is a libp2p peer reached through `libp2p_module`:
  accounts_ui starts its own TCP node on `127.0.0.1` (or reuses one another module made) and sends
  each submission with `protocolRequest` on `/logos/accounts/relay/1.0.0`, 15 s timeout, adding
  `auth: {kind: "token", payload}` when a token is set
  ([#L247-L316](https://github.com/logos-co/logos-accounts-ui/blob/07ec432af65b02c74411a86b292f3c80520dccfd/src/AccountsBackend.cpp#L247-L316),
  [#L768-L779](https://github.com/logos-co/logos-accounts-ui/blob/07ec432af65b02c74411a86b292f3c80520dccfd/src/AccountsBackend.cpp#L768-L779)).
  The relay's multiaddr (ending in its peer id) and token are saved in
  `module_data/accounts_ui/vault-settings.ini`, chmod 0600; `LOGOS_ACCOUNTS_RELAY` /
  `LOGOS_ACCOUNTS_RELAY_TOKEN` fill them in until one is saved
  ([#L737-L766](https://github.com/logos-co/logos-accounts-ui/blob/07ec432af65b02c74411a86b292f3c80520dccfd/src/AccountsBackend.cpp#L737-L766)).
- **Backend `.rep` additions** ([AccountsBackend.rep#L14-L40](https://github.com/logos-co/logos-accounts-ui/blob/07ec432af65b02c74411a86b292f3c80520dccfd/src/AccountsBackend.rep#L14-L40),
  [#L109-L114](https://github.com/logos-co/logos-accounts-ui/blob/07ec432af65b02c74411a86b292f3c80520dccfd/src/AccountsBackend.rep#L109-L114)):
  PROPs `relaySupported` (the LEZ registry takes a relay; chat-store does not), `relay`,
  `relayToken`, `relayAvailable`, `sponsored` (default true: the relay pays for the next publish);
  SLOTs `useRelay(bool on)` and `chooseRelay(QString multiaddr, QString token)`. `storeUrl` now
  names the sequencer. The relay token is a **PROP**, so it is cached in the view's replica; the
  `.rep` header says it crosses only the one local socket between the host's view and its
  `ui-host` backend, like the password SLOTs.
- **Dependencies (new).** `metadata.json` declares `"dependencies": ["lez_core", "libp2p_module"]`,
  bare and unversioned, so installing Accounts pulls both and opening it loads both; 0.3.0 had none.
  It ships no `windows-x86_64` variant.

**json_rpc_bridge**: start-time config `{http: {host: 127.0.0.1 (non-loopback refused), port: 8645,
allowed_origins}, auth: {mode: none|bearer}, expose: {modules: [...]}}`; JSON-RPC `rpc.call`,
`<module>.<method>` aliases, `rpc.subscribe`, OpenRPC/OpenAPI/AsyncAPI discovery. Every call runs
with the bridge's own authority (README: "a confused deputy by construction"). Release runs
succeeded on 2026-09-10 and 09-17 (the latter re-pointed tag `json_rpc_bridge-v0.1.0`), but that
release and tag no longer exist and the index has no entry. Not installable from the catalog;
reason unverified.

---

## Shared Tor: `tor_module` and `tor_ui`

`tor_module` 0.2.0 and `tor_ui` 0.2.0 (both published 2026-11-28) are **catalog packages, not
bundled** in Basecamp 0.3.2. They give every module one Tor, so no user runs Tor themselves and no
wallet ships its own: `tor_module` runs [Arti](https://gitlab.torproject.org/tpo/core/arti) inside
its own module process ([README](https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/README.md#L1-L8)).
A wallet module that declares it gets it installed and loaded with it; `tor_ui` is installed only
on its own (no module depends on it), and the wallets reach it with the `tor.manage` intent.

**What `tor_module` offers** (contract: [`tor_module.lidl`](../modules/tor_module/tor_module.lidl)):
- **HTTP over IPC, per caller.** `request(spec, body)` → `{ok, request}` at once, then poll
  `response(request)` until `done` (`status, headers, trailers, body` base64, `http2`) or `failed`;
  `cancel(request)`. `spec` is `{method, url, headers: [[name, value]], http2, isolation, timeoutMs}`.
  https anywhere, plain http to onion services only, nothing on this computer or its network; TLS
  checked against the Mozilla roots; HTTP/2-only on request (gRPC, with trailers); a failing exit is
  retried on a fresh circuit, three tries in all. Limits: 64 requests in flight per module, 8 MB
  request body, 64 MB response, timeouts 1 s to 10 min (60 s default)
  ([README L10-L51](https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/README.md#L10-L51)).
  The module is `concurrency: "single"` and you poll rather than wait, so a reply reaches its caller
  alone; a `multi` module's results would travel as events every connected module sees.
- **No shared circuits between modules.** Requests with the same `isolation` key may share a
  circuit (and an HTTP/2 connection); with none, each gets its own; two modules never share one,
  whatever keys they pick.
- **A SOCKS port on loopback** for connections that are not HTTP (Bitcoin peers, Electrum, Monero's
  wallet2, monerod's `--tx-proxy`) and for programs outside Logos: on by default at
  `127.0.0.1:9250` (clear of a system Tor's 9050 and Tor Browser's 9150), or a free loopback port
  when 9250 is taken, as by another Logos profile's Tor. SOCKS4, 4a and 5, `CONNECT` only, names
  resolved at the exit. Circuits follow the SOCKS credentials (like `IsolateSOCKSAuth`); streams
  without credentials may share. **No authentication**: any program on this computer can use it.
  The user can turn it off, or move it, in the Tor app; `status().socks` is then `null`, and a wallet
  set to the built-in Tor fails closed rather than going direct
  ([README L84-L110](https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/README.md#L84-L110)).
- **Status.** `status()` → `{ok, state: idle|connecting|ready|blocked|failed, progress, detail,
  socks, since, joinMs, blockage}`; event `status_changed(payload)` carries the same reply when the
  state, progress or SOCKS port changes. **Tor starts when an app needs it**: loaded, it reads
  `idle` and connects nowhere; a request, a SOCKS client, or a `status()` call from another module
  starts the join, and it then runs until unloaded. A module that asks counts as "following Tor"
  for 90 s and is listed in the Tor app
  ([README L53-L82](https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/README.md#L53-L82)).
- **Cost** (upstream, macOS release build): first join about 14 s and 6.7 MB down; later joins
  under 1 s; 40–80 MB of memory; about 40 MB of directory cache.

**Gating** ([gate.rs](https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/rust-lib/src/gate.rs#L1-L42),
[glue.rs#L115-L192](https://github.com/logos-co/logos-tor-module/blob/8a2ff25e6229293431293d31ed50b3f3bc1dfebc/rust-lib/src/glue.rs#L115-L192)):

| methods | admits |
|---|---|
| `status` | anyone; a named module's call (other than `tor_ui`) also starts an idle Tor and marks it as following |
| `request`, `response`, `cancel` | any **named** module; `response`/`cancel` only for the module that started that request; the host anchor (`logosctl call`) only if `callers.json` says `allowHost` |
| `usage`, `settings`, `set_socks`, `log_tail`, `reconnect`, `forget_data` | **`tor_ui` only**; other callers get `not authorized` |

`callers.json` in the module's instance dir, `{"modules": [...], "allowHost": true}`, admits more,
for tests; absent or malformed, only the defaults. So no module can turn the SOCKS port off or read
another module's traffic figures, but nothing stops a co-loaded module, or any local program, from
using the SOCKS port.

**Who uses it** (registry `requiredBy`, plus modules that call it by name without declaring it):

| module | how | declared? |
|---|---|---|
| `monero_node_module` | reads `status().socks`; its own RPC calls and wallet2's (through the core) go over the SOCKS port; the Tor app lists it as the Monero wallet | yes, `~0.2.0` |
| `monerod_module` | `status()` + `status_changed` to set and follow `--tx-proxy` (mainnet `txProxy`) | **no**: called by name, falls back to `127.0.0.1:9250` |
| `bitcoin_node_module` | SOCKS port for Kyoto peers and Electrum servers | yes |
| `bitcoind_module` | follows the SOCKS port for its own transactions (private broadcast) | **no**: called by name |
| `zcash_wallet_core_module` | IPC `request`s: each lightwalletd gRPC call is one HTTP/2 request | yes |
| `zcash_node_module` | IPC `request`s for its servers' live health | yes |
| `tor_ui` | the management calls above | yes, `~0.2.0` |

`beacon_api_module` does not use it: it takes a `socks5h://` proxy of its own configuring
("Tor-ready"), which could be pointed at this port (inferred). `monero_wallet_ui`,
`zcash_wallet_ui` and `bitcoin_wallet_ui` raise `tor.manage` from their "Manage Tor…" buttons.

**`tor_ui`** (the "Tor" app, [README](https://github.com/logos-co/logos-tor-ui/blob/c1b65f365858f8ae1d0491755bdf701154a9aa5a/README.md#L13-L48)):
status in Arti's words (Idle, Connecting with progress, Ready, Blocked, Failed) and how long the last
join took, with **Reconnect** (Start on an idle Tor; same SOCKS port); **Apps using Tor**, the modules
that asked in the last 90 s and what each received (SOCKS traffic is counted together, not per app);
**Since Tor started**: bytes, connections, Tor's files on disk, memory; the privacy text ("what Tor
hides, and what it doesn't", and a pointer to Tor Browser's bridges for a blocked user, as the app
has no bridges yet); **Advanced**: the SOCKS port switch and address (both directions behind a
warning), **Forget Tor's data** behind a confirmation, and the in-memory log. It polls `status()`,
`usage()`, `settings()` and `log_tail()` every 2 s. Its `.rep` holds no secret
([interface.rep](../modules/tor_ui/interface.rep)). It provides `tor.manage` (handoff, no params).

**Persistence:** `settings.json` (the SOCKS choice) and `arti/` (guard state and directory cache,
readable by the user alone) in `tor_module`'s instance dir; the log is in memory only (500 entries),
with addresses scrubbed by Arti.

---

## Querying these from another module or a script

- **Universal C++ module** (declare the dependency so the typed client is generated):
  `modules().package_downloader.start()` then `modules().package_downloader.getCatalog()`, `modules().modules_state.is_ready("lez_core")`.
- **Qt UI backend**: `LogosModules logos(api); logos.package_manager.getInstalledModules();`
  `logos.modules_state.on("module_state_changed", cb)`.
- **C ABI (Nim/Rust/C)**: `lp_client* c = lp_client_create("modules_state", "my_module", NULL, NULL);`
  `lp_invoke(c, "list_modules", "[]", 5000, &res, &err);`
  `lp_subscribe(c, "module_state_changed", cb, ud)` — `data_json` is the event's argument array
  ([logos_protocol.h#L380-L530](https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_protocol.h#L380-L530)).
- **ui_qml app (QML)**: `logos.request("packages.install", {name: "lez_core"}, cb)` with
  `"uses": [{"intent": "packages.install"}]`.
- **Headless daemon**: `logoscore call package_downloader getCatalog` (since logosctl 0.3.2 the
  daemon starts the downloader as it loads it, [logos-logoscore-cli#175](https://github.com/logos-co/logos-logoscore-cli/pull/175);
  on an older daemon call `start` first),
  `logoscore call modules_state list_modules`, `logoscore watch modules_state --event
  module_state_changed` (retry if it answers `WATCH_FAILED`; an empty optional is `'json:null'`).
- **CLIs without a runtime**: `lgpd list|search|info|download` (catalog), `lgpm --modules-dir …
  install --file x.lgx | list | deps | dependents` (local).
- **Raw catalog**: `curl -sL https://github.com/logos-co/logos-modules-release/releases/download/index/index.json`.
- **Tor**: declare `tor_module` and read `status().socks` for the SOCKS port (never assume 9250), or
  use `request`/`response` for HTTP(S); subscribe to `status_changed` with a `status()` poll as the
  backstop. `logosctl call tor_module status` answers the host anchor without starting Tor (from
  reading `glue.rs`; not run); `request` from the CLI needs `allowHost` in `callers.json`.

## Config & persistence

| module | persisted | where |
|---|---|---|
| package_downloader | `repositories.json` `{schemaVersion, defaultDisabled, defaultRemoved, followIncludes, downloadSource, repositories:[{url, enabled}]}` | `<instance>/`; XDG `~/.config/logos/package-downloader/` outside a host |
| package_manager | installed packages; trusted keys | user dirs; keyring default `~/.config/logos/trusted-keys/` |
| capability_module | nothing (tokens + restrictions in memory, re-registered each boot) | — |
| modules_state | nothing (rebuilt from the host snapshot) | — |
| openmetrics | nothing; config passed to `start` | — |
| accounts_ui | vault files; relay address + token (0600) | `module_data/accounts_ui/vault`, `module_data/accounts_ui/vault-settings.ini` |
| tor_module | SOCKS choice; Arti state + directory cache | `<instance>/settings.json`, `<instance>/arti/` |

## Gotchas & open questions

- **Signatures are inert today**: no catalog version is signed, `trustedSigners` is empty, and the
  policy is `warn`. Integrity rests on HTTPS + GitHub releases + `rootHash` binding of file to index.
- **Everything installs code**: with no access policy, any loaded module can `installPlugin` an
  arbitrary `.lgx` or add a repository. Assume a malicious module is game over for the session.
- **Dev vs portable variants** silently partition the world (see Install & variant model).
- **Unknown method → a result, not a transport error.** At liblogos's logos-protocol pin `9d59f5d` a
  provider's refusal (`unknown_method`, `invalid_args`, `dispatch_failed`) arrives as a *result*, the
  `{code, message, origin}` object, which the generated wrappers fold; a provider built before the
  "unknown-method wave" ([#462](https://github.com/logos-co/logos-basecamp/pull/462)) still answers
  a bare `null` ([logos_protocol.h#L490-L496](https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_protocol.h#L490-L496)).
  `modules_state.module_record` answers `null` for "not known". Check the method exists.
- **3 s ack window**: a headless caller of `requestUninstall` with no listener always gets
  `uninstallCancelled`; scripts should use `uninstallPackage`.
- **First call races the token push**; the capability push has a 3 s timeout, so calling out from
  your own initializer to a module that has not published can fail fast with `""`.
- `package_downloader` starts the Logos Storage node on its own when `storage_module` is ready, but
  only after a consumer's `start()`. Basecamp 0.3.2 loads `storage_module` at startup (as an installed
  optional of `package_downloader`) and starts the downloader as soon as it loads, so the node comes
  up at launch; a stop in the Storage UI then sticks ([#474](https://github.com/logos-co/logos-basecamp/pull/474)).
- A module or script that uses `package_downloader` should call `start()` before its first call. It
  is idempotent, and a host that has not started it (or a reload) leaves every other call refused.
- `logos-modules-release` has a `release-logos-accounts-module.yml` workflow but no
  `accounts_module` submodule or index entry; `accounts_module` (referenced by liblogos/Basecamp
  access-policy examples) is not in the default catalog.
- The catalog is mutable history: a release built while a submodule pointer was wrong stays in the
  index (e.g. `logos_execution_zone` 1.0.0, see `stacks/blockchain-lez.md`).
- **Tor is a catalog package with undeclared callers.** `monerod_module` and `bitcoind_module`
  call `tor_module` by name without listing it, so neither installs it, and under
  `--access-policy enforce` those calls would be refused (they then fall back to the default
  port `127.0.0.1:9250`; inferred from their sources, not run). The modules that do declare it
  (`monero_node_module`, `bitcoin_node_module`, `zcash_wallet_core_module`, `zcash_node_module`)
  pull it in, but not `tor_ui`, so a wallet's "Manage Tor…" answers `unavailable` until the user
  installs the Tor app.
- Tor's SOCKS port is unauthenticated by design and on by default; turning it off in `tor_ui`
  stops the Bitcoin and Monero wallets' Tor routes (fail-closed), not the Zcash ones, which use IPC.
