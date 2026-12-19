# Storage stack

**Pinned at:** storage_module 3.2.0 (`ecea43a`) in the catalog, with 3.1.1 (`4ec6b55`) bundled;
storage_ui 3.2.0 (`70fbec5`); Basecamp 0.4.2 (`12e3506`).

Scope: Logos Basecamp 0.4.2 (2026-12-11) and its default catalog, index 2026-12-16
(2026-12-16T02:22Z). `storage_module` 3.1.1 is **bundled** in Basecamp
(flake input `logos-storage-module/v3.1.1`, locked to `4ec6b55`, consumed by the bundled package downloader,
[basecamp flake.nix L40-L41](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/flake.nix#L40-L41)).
The 2026-12-16 index has 3.2.0 (`ecea43a`, released 2026-12-15, signed by Logos), so the catalog is
now one version ahead of the bundled copy. A Basecamp 0.4.2 user runs the bundled 3.1.1 until they
upgrade `storage_module` from the catalog (see [Which copy runs](#which-copy-runs)). 3.2.0 moves to
libstorage v0.6.1, which hashes names differently, so names don't carry over between the two
versions. It also adds `nameList()`, makes `nameRefresh` take a signed name record, and cancels a
download's network search when its setup times out
([#131](https://github.com/logos-co/logos-storage-module/pull/131); see [Key flows](#key-flows)).
3.1.1's one change from 3.1.0 is that the first start copies the old data when
the move to the persistence folder crosses filesystems
([#127](https://github.com/logos-co/logos-storage-module/pull/127)). `storage_ui` 3.2.0 comes from the
catalog; it now runs its backend as the core module `storage_ui_backend` (see
[storage_ui](#storage_ui)). Since 3.0.2 the module moved its config and data into the host's
per-instance directory, dropped the compiled-in Mix relay lists for service discovery, added a naming service and
`nodeConfig()`, and moved libstorage from `v0.5.3` to `v0.6.0` (now through nim-ffi; `v0.6.1` in
3.2.0). Sources read at the commits in `registry.json` (3.2.0); links are commit-pinned, and a link
at `4ec6b55` describes the bundled 3.1.1. "Unverified" = read in code/docs, not exercised at
runtime.

## Summary

`storage_module` is a C++ "universal" Logos module wrapping `libstorage` (C API built from
`logos-storage-nim`, the Codex lineage). It runs one content-addressed p2p storage node per
Logos Core host: upload a file → get a CID (`zDvZ…`); anyone on the same network downloads by
CID, which also replicates it. Lifecycle is `init(cfg)` → `start()` → … → `stop()` →
`destroy()`; a restart is `destroy()` → `init()` → `start()`, never `stop()` → `start()`. Uploads,
downloads, manifest fetches, removals and name operations complete asynchronously through
thirteen events whose single argument is a JSON string. Mix (privacy routing for DHT lookups and
downloads) is built in. Config, log and data now live in the module's **per-instance persistence
directory** (`<base>/module_data/storage_module/<id>/` in Basecamp), no longer in
`$HOME/.logos_storage/`; the first `init` after the update moves the old data there.

The node is shared by every consumer in the host. In Basecamp 0.4.0 the package downloader no
longer starts it as soon as it is started: Basecamp asks for it with `package_downloader.startStorage()`
unless the download source is GitHub only (`http`), and the downloader also starts it for the first
download that needs it. On first run nothing starts until onboarding picks the source (see
[Basecamp and the package downloader](#basecamp-and-the-package-downloader)). `storage_ui` attaches
to that node. The catalog's `urls` include entries of the form `logos:logos.dev:zDvZ…` next to the
GitHub URL: `logos:<network>:<cid>`, a storage download the downloader takes only when the
`network` in the storage module's saved config equals `<network>`; otherwise it skips the entry
(logging to stderr) and uses the HTTPS URL
([storage_fetcher.cpp L279-L303](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/storage_fetcher.cpp#L279-L303),
the downloader commit Basecamp 0.4.0 locks).

## Modules

| module | type / interface | role | depends on | catalog version | pinned source |
|---|---|---|---|---|---|
| [`storage_module`](../modules/storage_module/README.md) | core / universal (C++ header codegen; `impl_header: storage_module_plugin.h`) | libstorage node: upload/download by CID, manifests, names, quota, Mix | none (ships `libstorage.{so,dylib,dll}`) | 3.2.0 (3.1.1 bundled) | logos-storage-module `ecea43a` (tag v3.2.0); bundled `4ec6b55` (tag v3.1.1) |
| [`storage_ui`](../modules/storage_ui/README.md) | ui_qml, `"backend": "module"` (C++ `StorageBackend` as core module `storage_ui_backend` + QML, `.rep`) | file-sharing app: onboarding, upload, fetch manifest or name, download, delete, names | `storage_module` | 3.2.0 | logos-storage-ui `70fbec5` (tag v3.2.0) |

Platforms: darwin-arm64, linux-amd64, linux-arm64, windows-x86_64 for both. Repos carry a
`CLAUDE.md` ([storage-module](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/CLAUDE.md),
[storage-ui](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/CLAUDE.md))
and Sphinx docs ([docs/index.rst](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/docs/index.rst)).

`storage_module` is the one module Basecamp 0.4.0 ships that a catalog package may replace from any
publisher: every other bundled name is reserved for Logos-signed packages. In 0.4.2 that holds only
where Logos's catalogue doesn't list it; with Logos's catalogue, as in every build Logos publishes,
only a Logos-signed copy installs
([InstallTrust.h L87-L99](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/InstallTrust.h#L87-L99),
[InstallTrust.cpp L124-L127](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/InstallTrust.cpp#L124-L127)).

### Which copy runs

A Basecamp 0.4.2 user runs the bundled 3.1.1 until they upgrade `storage_module` in Package
Manager; Basecamp does not install the catalog's 3.2.0 on its own. 3.2.0 is signed by Logos, so
0.4.2 lets it replace the bundled copy. The upgrade writes 3.2.0 to the user modules directory. The
embedded 3.1.1 stays, but the package scan keeps the newest version of each name, so 3.2.0 is the one
used from then on
([package_manager_lib.cpp L776-L778](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L776-L778),
[L841-L844](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L841-L844);
see [platform.md](platform.md#install--variant-model)). Installing the Storage app does not pull
3.2.0: `storage_ui` 3.2.0 declares `"dependencies": ["storage_module"]` with no version range
([metadata.json L13](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/metadata.json#L13)),
so the bundled copy already meets it, and the resolver leaves out a transitive dependency that is
met on disk. Basecamp's app list also rates an app by its dependencies, so it may mark the
Storage app as upgradable while 3.1.1 runs
([AppsModel.cpp L275-L302](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/AppsModel.cpp#L275-L302);
what that action installs was not traced). 3.2.0 changes no config key or migration, so it reads
the same `config.json` and block store. Read from the source, not run.

## Dependency / call direction

```mermaid
graph LR
  storage_ui["storage_ui (its backend, storage_ui_backend)"] -->|init/start/uploadUrl/downloadToUrl/namePublish…| storage_module
  basecamp["Basecamp PackageCoordinator"] -->|"startStorage() unless source is http"| downloader
  downloader["package_downloader (bundled)"] -->|"loadConfigOrDefault/init/start; fetches .lgx by logos:<network>:<cid>, HTTPS fallback"| storage_module
  other["your module"] --> storage_module
  storage_module -->|in-process C FFI (nim-ffi), async callbacks| libstorage[("libstorage v0.6.1, bundled 3.1.1: v0.6.0")]
  libstorage -->|libp2p TCP listen-port, DHT, Mix| net((logos.test / logos.dev storage network))
  storage_module -. "events storageStart … storageNameResolveKeyDone, JSON string" .-> storage_ui
```

## API (generated contract)

From `nix build github:logos-co/logos-storage-module/ecea43aed02afd33c30b13779d22c5e3d18b3936#lidl`
([storage_module.lidl](../modules/storage_module/storage_module.lidl), 3.2.0);
doc comments in [storage_module_plugin.h](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.h).
New since 3.0.2: `nodeConfig()`, seven name methods (the `name*` ones and `isNameKey`) and four
`storageName*Done` events.
New in 3.2.0: `nameList()`, and `nameRefresh(nameKey, record)` replaces `nameRefresh(nameKey)`.
The bundled 3.1.1 has neither: its `nameRefresh` takes only the name key
([3.1.1 plugin.h L434-L439](https://github.com/logos-co/logos-storage-module/blob/4ec6b55e89a1156ba2b4cc92a8a3e41ae003f3f0/src/storage_module_plugin.h#L434-L439)).
Nothing else was added, removed or changed signature.

| group | methods | sync? |
|---|---|---|
| config | `loadConfigOrDefault() -> result` (JSON string); `nodeConfig() -> result` (the config the node was created with, `network` replaced by its bootstrap nodes) | sync |
| lifecycle | `init(cfg: tstr) -> bool`, `start() -> bool`, `stop() -> result`, `destroy() -> result`, `isRunning() -> bool` | init/destroy sync; start/stop async (events) |
| info | `libstorageVersion()`, `moduleVersion() -> tstr`, `dataDir()`, `network()`, `peerId()`, `spr()`, `debug()`, `collectMetrics() -> {tstr:any}`, `updateLogLevel(level)` | sync |
| peers | `connect(peerId: tstr, peerAddresses: [tstr]) -> result` | async → `storageConnect` |
| upload | `uploadUrl(filePath, chunkSize: int, advertise: bool)` → sessionId; manual: `uploadInit(filename, chunkSize, advertise)` → sessionId, `uploadChunk(sessionId, chunk: tstr)`, `uploadFinalize(sessionId)` → **CID**, `uploadCancel(sessionId)` | uploadUrl/uploadChunk async |
| download | `downloadManifest(cid, isPrivate, advertise)`; `downloadToUrl(cid, filePath, local, chunkSize, isPrivate, advertise)` → sessionId (= cid); `downloadChunks(cid, local, chunkSize, isPrivate, advertise)`; `downloadCancel(sessionId)` | async |
| data mgmt | `exists(cid)` → bool; `fetch(cid, isPrivate, advertise)` (background, **no completion event**); `remove(cid)` → `storageRemoveDone`; `manifests()` → `[{cid, treeCid, datasetSize, blockSize, filename, mimetype}]`; `space()` → `{totalBlocks, quotaMaxBytes, quotaUsedBytes, quotaReservedBytes}`; `getAdvertise(cid)`, `setAdvertise(cid, bool)` | remove async, rest sync |
| names | `namePublish(label, cid, seqnum: ?int)` → `storageNamePublishDone`; `nameStopPublishing(label)`; `nameList()` → `[{label, cid, nameKey}]` (3.2.0); `nameRefresh(nameKey, record)` → `storageNameRefreshDone` (3.1.1: `nameRefresh(nameKey)`); `nameResolve(nameKey)` → `storageNameResolveDone`; `nameResolveKey(peerId, label)` → `storageNameResolveKeyDone`; `isNameKey(key)` → bool | publish/refresh/resolve async; stop/list/isNameKey sync |
| headless | `importFiles(path)` — `uploadUrl` for each regular file, no return | fire-and-forget |

Return convention: `init`/`start`/`isRunning` return a bare `bool` (no error string, reasons
only on the module's stderr); everything else `StdLogosResult {success, value, error}`.
Default `chunkSize` is 65536. `libstorageVersion()` no longer needs a context
([plugin.h L155-L165](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.h#L155-L165),
[cpp L1242-L1249](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L1242-L1249));
`network()` and `nodeConfig()` fail with "Storage context not initialized." when there is none,
so they are the way to ask whether a context exists
([cpp L1258-L1272](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L1258-L1272)).

## Key flows

**Node lifecycle** ([plugin.h L29-L153](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.h#L29-L153)):
1. `cfg = loadConfigOrDefault()`: the saved config migrated to `config-version` 6, or a default.
   Fails with "No persistence directory" outside a host, and with "Invalid configuration: unknown
   network: …" for a network the module has no preset for
   ([cpp L983-L997](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L983-L997)).
   It writes nothing.
2. `init(cfg)`: creates the libstorage context (10 s budget); **once per context** (a second call
   returns `false`). Fills `data-dir` if absent, turns `network` into that network's bootstrap nodes,
   rejects an unknown network, moves pre-v5 data (below), then writes `cfg` to `config.json` in the
   persistence directory
   ([cpp L999-L1078](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L999-L1078)).
   `init` does not migrate and does not fill `log-file`/`log-format`: pass it what
   `loadConfigOrDefault()` returned.
3. `start()` → event `storageStart {success, message}`. Already running → succeeds and emits
   immediately; starting/stopping, or no context → returns `false`
   ([cpp L1080-L1133](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L1080-L1133)).
4. `stop()` → `storageStop {success, message}`. **Starting again after `stop()` is not supported**:
   libp2p cannot restart a `Switch` and "the node comes back broken"
   ([CLAUDE.md L7-L9](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/CLAUDE.md#L7-L9)).
   The module does not refuse it: `start()` on a stopped context dispatches. To restart or apply a
   new config: `destroy()` → `init(newCfg)` → `start()`. `destroy()` now stops and closes a running
   node itself; it fails only while starting or stopping
   ([plugin.h L125-L145](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.h#L125-L145)).
   On module unload, `aboutToUnload` stops and destroys the node on its own thread and reports
   asynchronously (the host waits up to 10 s)
   ([cpp L1190-L1238](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L1190-L1238)).

**Upload (file)**: `uploadUrl("/abs/path", 65536, true)` → sessionId; events
`storageUploadProgress {success, sessionId, bytes, total}` (≤ 1 per percent) then
`storageUploadDone {success, sessionId, cid | error}`. The path is opened by the
storage_module process, so it must be readable there (absolute path, regular file).

**Upload (stream)**: `uploadInit(filename, chunkSize, advertise)` → sessionId; repeat
`uploadChunk(sessionId, chunk)` (one `storageUploadProgress` per chunk; a failed chunk does not
cancel the session); `uploadFinalize(sessionId)` returns the CID synchronously.

**Download**: optional `downloadManifest(cid, isPrivate, advertise)` →
`storageDownloadManifestDone {success, cid, manifest{manifestVersion, treeCid, datasetSize,
blockSize, filename, mimetype} | error}`; then
`downloadToUrl(cid, "/abs/dest", local=false, 65536, isPrivate, advertise)` →
`storageDownloadProgress {success, sessionId, bytes, total}` … `storageDownloadDone {success,
sessionId, error?}`. `downloadToUrl` fetches the manifest first and **blocks the caller** until it
has it (up to 30 s) and the session is set up (up to another 30 s); without a manifest it returns
"Failed to start download." and emits nothing. Its `local` argument now has no effect
([plugin.h L336-L356](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.h#L336-L356),
[cpp L1417-L1467](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L1417-L1467)).
In 3.2.0 a session setup that times out also cancels the network search, which 3.1.1 left running
([cpp L1431-L1443](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L1431-L1443)).
With libstorage v0.6.1 one download's search no longer holds up the setup of the others (v0.6.0 set
them up one at a time), but a second download of the same CID during that search fails at once
with "Failed to start download."
([library README L170](https://github.com/logos-storage/logos-storage-nim/blob/4fb2fec27a456101844f5a5dc9e4c37eddcec385/library/README.md#L170);
code-derived, not run).
`downloadChunks` instead streams `storageDownloadProgress {chunk: <base64>}` per chunk (not
throttled); its `local=true` still fails when the CID is not stored locally. `fetch` now waits up to
30 s for the manifest before it returns, then downloads the blocks in the background.

**Names** ([plugin.h L416-L476](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.h#L416-L476)):
`namePublish(label, cid, seqnum?)` shares a dataset CID under a label; `storageNamePublishDone`
carries `{success, label, cid, nameKey | error}`. Publishing the same label again points the name
at a new CID. `seqnum` defaults to the current Unix time; it may not be negative or lower than the
stored one. The publish succeeds even when the DHT cannot be reached. Others resolve with
`nameResolve(nameKey)` or `nameResolveKey(peerId, label)` (event `cid` is empty when the DHT has
no record). `nameStopPublishing(label)` only deletes the record locally: it stays in the DHT until it
expires. `nameList()` (new in 3.2.0) returns the names the node publishes, one
`{label, cid, nameKey}` per label, synchronously. In 3.2.0 `nameRefresh(nameKey, record)` advertises
a signed name record, in base64url, that another key may have signed: the doctest makes one with the
`name_record` tool of logos-storage-nim v0.6.1, without a node, as a CI would. The node neither keeps
nor republishes it. The refresh fails when the record is not valid for the name key, when the node
holds a newer one, or when no peer stores it. In the bundled 3.1.1, `nameRefresh(nameKey)` instead
read the record from the DHT and advertised it again, so any node could refresh any name. The name
calls take no `isPrivate`, so
resolution is not requested over Mix (whether libstorage routes it over Mix anyway is
**unverified**). Doctest: [storage-module-naming.test.yaml](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/doctests/storage-module-naming.test.yaml).

**Name keys changed in 3.2.0.** libstorage v0.6.1 hashes a CBOR map of the public key and the
label, where v0.6.0 hashed the two one after the other
([record.nim L199-L213](https://github.com/logos-storage/logos-storage-nim/blob/4fb2fec27a456101844f5a5dc9e4c37eddcec385/storage/naming/record.nim#L199-L213),
[#1615](https://github.com/logos-storage/logos-storage-nim/pull/1615)). The same peer and label give
a different name key, and each version's DHT validator refuses a record whose name is not its own
hash ([v0.6.1 L249-L271](https://github.com/logos-storage/logos-storage-nim/blob/4fb2fec27a456101844f5a5dc9e4c37eddcec385/storage/naming/record.nim#L249-L271),
[v0.6.0 L240-L255](https://github.com/logos-storage/logos-storage-nim/blob/e614fea314da7502c26bff765eb5a69e4c95e4a6/storage/naming/record.nim#L240-L255)),
so a 3.1.1 node and a 3.2.0 node cannot resolve each other's names. On its first start 3.2.0 deletes
the names stored by 3.1.1 and logs a warning to publish each label again, which gives it a new name
key ([publisher.nim L226-L255](https://github.com/logos-storage/logos-storage-nim/blob/4fb2fec27a456101844f5a5dc9e4c37eddcec385/storage/naming/publisher.nim#L226-L255)).
Code-derived, not run.

**CIDs**: manifest CID like `zDvZRwzm…` (what you share); `treeCid` like `zDzS…`. A download
replicates the dataset and (with `advertise=true`) serves it onward. A name key is not a CID;
`isNameKey(key)` tells them apart without asking the DHT.

All event payloads: one `tstr` holding JSON ([plugin.h L539-L692](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.h#L539-L692));
parse `data[0]`.

## Events

| event | payload (JSON string) | emitted by |
|---|---|---|
| `storageStart` / `storageStop` | `{success, message}` | `start` / `stop` |
| `storageConnect` | `{success, message}` | `connect` |
| `storageUploadProgress` | `{success, sessionId, bytes?, total, error?}` | `uploadUrl`, `uploadChunk` |
| `storageUploadDone` | `{success, sessionId, cid?, error?}` | `uploadUrl` |
| `storageDownloadProgress` | `{success:true, sessionId, bytes, total}` or `{…, chunk: base64}` | `downloadToUrl` / `downloadChunks` |
| `storageDownloadDone` | `{success, sessionId, error?}` | both downloads |
| `storageDownloadManifestDone` | `{success, cid, manifest?, error?}` | `downloadManifest` |
| `storageRemoveDone` | `{success, cid, error?}` | `remove` |
| `storageNamePublishDone` | `{success, label, cid, nameKey?, error?}` | `namePublish` |
| `storageNameRefreshDone` | `{success, nameKey, error?}` | `nameRefresh` |
| `storageNameResolveDone` | `{success, nameKey, cid?, error?}` | `nameResolve` |
| `storageNameResolveKeyDone` | `{success, peerId, label, cid?, error?}` | `nameResolveKey` |

Events are host-wide: any subscriber sees every session's events, including those started by the
package downloader or `storage_ui`. Correlate by `sessionId` / `cid` / `label` / `nameKey`.

## Configuration & presets

`init` takes a JSON object; every key optional (full example in
[plugin.h L46-L109](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.h#L46-L109);
names mirror `conf.nim` in logos-storage-nim, the source of truth per CLAUDE.md; `network`,
`data-dir`, `log-file` and `log-format` are the module's own).

| key | default | notes |
|---|---|---|
| `network` | none for `init`; `logos.test` from `loadConfigOrDefault()` | presets `logos.test` and `logos.dev`, six bootstrap SPRs each, compiled in from [network-presets.json](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/network-presets.json) (3.2.0 regenerated it: the same nodes, newly signed records); `codex.dev` is gone; an unknown name fails `init`; a non-empty `bootstrap-node` overrides the preset ([index.rst L195-L219](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/docs/index.rst#L195-L219)). `init` without `network` or `bootstrap-node` bootstraps from no one |
| `bootstrap-node` | `[]` | own network: start the first node without `network` and with `nat: extip:<IP>`, others bootstrap from its `spr()`. `no-bootstrap-node` is gone (dropped by the v4 migration) |
| `data-dir` | `data` in the persistence directory | filled by `init` and `loadConfigOrDefault` when absent ([cpp L811-L823](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L811-L823)) |
| `log-file` / `log-format` | `storage.log` in the persistence directory / `none` | set by `loadConfigOrDefault` (v5 migration), not by `init`; the file is emptied on each `init` |
| `listen-port` | `0` (random) | TCP; also carries peer discovery (no UDP disc port since config v3) |
| `nat` | `auto` | or `extip:<IP>`; legacy values are dropped on migration |
| `storage-quota` | 21474836480 (20 GiB) | |
| `mix-enabled` | `false` per docs; `true` from `loadConfigOrDefault()` unless a custom bootstrap list is set | see below |
| `log-level`, `metrics*`, `max-peers`, `block-ttl` (30d), `nat-*` tuning | see header | `nat-schedule-interval` migrated to `60s` (libstorage default `2m`) |

Mix: with `mix-enabled` true, the node finds the Mix relays and DHT proxies **through service
discovery**. The compiled-in relay lists are gone, and the v6 migration deletes saved
`dht-mix-proxy` and `mix-pool-json`
([cpp L779-L785](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L779-L785),
[index.rst L324-L352](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/docs/index.rst#L324-L352)).
`isPrivate=true` tunnels downloads/DHT lookups over Mix (KB/s speeds); full privacy also needs
`advertise=false`. Reading of the migration code
([cpp L681-L785](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L681-L785)):
with nothing saved, `loadConfigOrDefault()` returns `mix-enabled: true`,
`nat-schedule-interval: "60s"`, `network: "logos.test"`, and `data-dir`/`log-file`/`log-format`
in the persistence directory (code-derived, unverified at runtime).

## Persistence

- `<persistence>/config.json`: last successful `init` config, written as compact JSON
  ([cpp L863-L888](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L863-L888)).
  `<persistence>/data` (block repository, `repo-kind: fs`) and `<persistence>/storage.log` sit next
  to it.
- `<persistence>` is the directory the host gives the module instance
  ([README L133-L152](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/README.md#L133-L152)):
  Basecamp `~/.local/share/Logos/LogosBasecamp/module_data/storage_module/<id>` on Linux
  (`~/Library/Application Support/Logos/LogosBasecamp/…` on macOS, `%APPDATA%\Logos\LogosBasecamp\…`
  on Windows; `LogosBasecampDev` for a source build; under `--user-dir`/`LOGOS_USER_DIR` if set);
  `logosctl` `~/.logosctl/data/storage_module/<id>`. Outside a host there is none, and
  `loadConfigOrDefault()` fails.
- So Basecamp and `logoscore`/`logosctl` no longer share a config or a block store; every consumer
  inside one host still shares the one node and its `config.json`.
- **Migration from `~/.logos_storage`** (config versions before 5,
  [cpp L827-L981](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L827-L981)):
  with no `config.json` in the persistence directory, `loadConfigOrDefault()` reads
  `~/.logos_storage/config.json` and migrates it, pointing `data-dir` at `<persistence>/data` even if the
  old one was custom. The first successful `init` then **renames** the old `data-dir` into
  `<persistence>/data`, writes the new config, deletes `~/.logos_storage/config.json` and removes
  `~/.logos_storage` if it is empty. Since 3.1.1 a rename that fails because the two sit on
  different filesystems falls back to a recursive copy, then deletes the old directory; a copy that
  fails is removed so the next start can retry
  ([cpp L959-L980](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L959-L980)).
  Any other failure (or a failed copy) makes `init` return `false`. The first host to run 3.1.0 or
  later takes the data; another host on the same account starts from an empty store (code-derived,
  unverified at runtime).
- The plugin and `libstorage` must sit in the same directory (`@loader_path` linkage).

## Basecamp and the package downloader

Basecamp 0.4.0 bundles `package_downloader` `cd3a504` (was `7b0ca8b`), which changed how the node
comes up:

- Basecamp still loads `storage_module` at startup as an installed optional of `package_downloader`
  ([main.cpp L636-L641](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L636-L641),
  [L695-L702](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L695-L702)).
- `package_downloader.start()` no longer brings the node up. The node starts on the first download
  from a `logos:` URL, which waits up to 10 s for it (90 s before Basecamp 0.4.2), or sooner through `startStorage()`: now, or once
  `storage_module` is ready, and again whenever `storage_module` comes back. Under download source
  `http` the node is never started and `startStorage()` is refused. `getStorageState()` →
  `{state: off|waiting|idle|starting|running|failed, error}` and the `storageStateChanged` event report
  the downloader's view
  ([impl.h L61-L76](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.h#L61-L76),
  [L103-L118](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.h#L103-L118)).
- Starting the node is still `isRunning` → `loadConfigOrDefault` → `init` (a `false` is read as
  "another consumer made the context") → `start` → `isRunning`
  ([storage_node.cpp L23-L77](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/storage_node.cpp#L23-L77)).
  Package downloads use `isPrivate=false` and `advertise=false`: the node neither announces nor
  serves the packages it fetched
  ([storage_fetcher_factory.cpp L14-L20](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/storage_fetcher_factory.cpp#L14-L20)).
- Which `logos:<network>:` URLs are usable follows the `network` of the storage module's **saved**
  config (`loadConfigOrDefault()`), read only while `storage_module` is ready, with a missing
  `network` read as `logos.test`
  ([storage_node.cpp L79-L115](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/storage_node.cpp#L79-L115)).
  `catalogChanged` now also fires on each successful `storageStart` and when `storage_module`
  becomes ready or goes away.
- Basecamp starts the downloader as soon as it is loaded and then calls `startStorage()`, **except
  on first run**, where nothing starts until onboarding picks a download source
  ([PackageCoordinator.cpp L321-L372](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L321-L372),
  [L1976-L2017](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L1976-L2017)).
  Quick setup picks `any` (Logos Storage, then GitHub); the advanced step lets the person tick
  GitHub and/or Logos Storage, giving `any`, `logos` or `http`
  ([OnboardingDownloadsStep.qml L11-L18](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/src/Basecamp/Shell/OnboardingDownloadsStep.qml#L11-L18),
  [OnboardingView.qml L118-L126](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/src/Basecamp/Shell/OnboardingView.qml#L118-L126)).
  Settings can change it later.
- Under `http`, Basecamp **unloads `storage_module`** unless `storage_ui` or another loaded module
  that depends on it is using it; switching back loads it again and calls `startStorage()`. "Retry"
  reloads `storage_module` and restarts the downloader
  ([PackageCoordinator.cpp L1901-L1965](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L1901-L1965),
  [L2019-L2094](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L2019-L2094)).

## storage_ui

Backend contract [StorageBackend.rep](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/StorageBackend.rep):
slots `init(configJson)`, `start/stop/destroy`, `uploadFile(QUrl)`, `downloadFile(cid, QUrl,
totalBytes, isPrivate)`, `cancelDownload(cid)`, `downloadManifest(cid, isPrivate)`,
`downloadManifests()`, `exists`, `remove`, `deleteFile(filePath)`, `fetch`, `publishName(label, cid)`,
`unpublishName(label)`, `fetchManifestOrName(key, isPrivate)`, `refreshSpace`,
`updateUserConfig/getUserConfig`, `getNodeConfig`, debug loggers; props `status`
(Stopped/Starting/Running/Stopping/Destroyed), `natReachability`, `mixRunning`. New in 3.1.0: a
Names tab (publish, move a name to another dataset, unpublish, fetch by name key), a download
Cancel button, and a delete that also removes the same-named file from the download folder after a
confirmation
([ui-guide.md L36-L44](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/docs/ui-guide.md#L36-L44)).
Defaults it shows ([StorageBackend.cpp L835-L857](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/StorageBackend.cpp#L835-L857)):
`data-dir` from `loadConfigOrDefault()`, `listen-port 8500`, `nat-schedule-interval 60s`,
`mix-enabled true`, `network logos.test`. Uploads use `uploadUrl(path, 65536, advertise=true)`;
downloads pass `advertise = !isPrivate`. Its own settings stay in the Qt preferences file; the
active config is the module's `config.json`.

New in 3.2.0: the backend runs as the core module `storage_ui_backend` (`"backend": "module"`,
[metadata.json L10](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/metadata.json#L10))
instead of in the host's UI process, built with logos-module-builder `c1572d8` (logos-cpp-sdk
`3bf5365`), so the app needs Basecamp 0.4.0 or later. The backend calls `storage_module` as
`storage_ui_backend`, which changes nothing there: `storage_module` checks no caller. Only the app's
own view, `core` and `intents_module` may call the backend; the app provides and uses no intent.
The `.rep` is unchanged and so is the backend's logic, apart from `restartOnboarding`: the
onboarding flag now lives only in the view's QML `Settings`, in Basecamp's process
([StorageBackend.cpp L727-L733](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/StorageBackend.cpp#L727-L733),
[Main.qml L61-L80](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/qml/Main.qml#L61-L80)).
The rest of 3.2.0 is layout: every screen and dialog fits a 390 px window, and errors show in the
design system's toast. Read from the source, not run.

`storage_ui` 3.2.0 works with either `storage_module`. Its dependency has no version range, it builds
against module 3.1.0's contract
([flake.nix L13](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/flake.nix#L13)),
and of the name calls it uses only `namePublish`, `nameStopPublishing`, `isNameKey` and
`nameResolve`, which module 3.2.0 left unchanged
([StorageBackend.cpp L642-L698](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/StorageBackend.cpp#L642-L698)).
It keeps its own list of published names in the view's `Settings`, because module 3.1.0 could not
list them ([ManifestTable.qml L35-L70](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/qml/ManifestTable.qml#L35-L70)).
After an upgrade to module 3.2.0 that list still shows the names and name keys the node has
deleted (see [Key flows](#key-flows)) until each label is published again (code-derived, not run).

Attach logic ([L72-L127](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/StorageBackend.cpp#L72-L127),
[L366-L434](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/StorageBackend.cpp#L366-L434)):
`init()` returning false while `libstorageVersion().success` is true is read as "a node another
consumer (the package downloader) already initialised" → attach; `isRunning()` true → treat as
started. Against module 3.1.0 and later that check no longer works: `libstorageVersion()`
succeeds without a context, so **any** failed `init` (bad config, unknown network, a failed data
move) is taken as an attach, reported as success, and the following `start()` fails with no context
(code-derived, not run). 3.2.0 keeps this logic, and its doctests no longer cover attaching to a
node another module started (dropped until rewritten for Basecamp). Start with its own status
`Stopped` destroys whatever context exists and inits a new one.
On `storageStop` success it immediately calls `destroy()`
([L153-L183](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/StorageBackend.cpp#L153-L183)),
and its view calls `start()` when it opens on a node that is not running
([StorageView.qml L50-L56](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/src/qml/StorageView.qml#L50-L56)).

## Using storage_module from another module

1. `metadata.json`: `"dependencies": ["storage_module"]`; add a flake input **named**
   `storage_module` (the builder resolves a dependency's contract from the same-named input; see
   `stacks/messaging.md` step 2 for the pattern). In Basecamp the module is already present
   (bundled), but under download source `http` Basecamp unloads it unless a loaded dependent holds
   it; outside Basecamp it must be installed. The bundled copy is 3.1.1 unless the person upgraded
   it: before calling `nameList()` or `nameRefresh(nameKey, record)`, check `moduleVersion()` (the
   version in its `metadata.json`) is 3.2.0 or later, and point the `storage_module` flake input at
   `v3.2.0` so the generated client has the new signatures.
2. Subscribe before acting: C++ `m_logos->storage_module.on("storageUploadDone", [](const
   QVariantList& d){ auto j = QJsonDocument::fromJson(d[0].toString().toUtf8()).object(); })`
   — same for the other events you need; register once (storage_ui guards with a flag).
3. Attach-or-create: `if (!storage_module.isRunning()) { if (!storage_module.nodeConfig().success)
   { cfg = loadConfigOrDefault(); if (!cfg.success || !init(cfg.value)) fail; } start(); /* wait
   storageStart */ }`. Use `nodeConfig()` (or `network()`), not `libstorageVersion()`, to tell "a
   context exists": only those fail without one.
4. Never `stop()`/`destroy()` a node you did not create; in Basecamp that is the package
   downloader's node. Never `stop()` and then `start()` the same context.
5. Upload with `uploadUrl(absPath, 65536, true)` and take the CID from `storageUploadDone`
   matched on `sessionId`; or `uploadInit`/`uploadChunk`/`uploadFinalize` for in-memory data.
6. Download with `downloadManifest` (optional, gives size/filename) then `downloadToUrl`; match
   `storageDownloadDone.sessionId == cid`. Use `exists(cid)` for cache hits (`downloadToUrl`'s
   `local` no longer does anything).
7. To share something that changes, `namePublish(label, newCid)` and hand out the `nameKey` from
   `storageNamePublishDone`; readers `nameResolve(nameKey)`. Readers on the other side of the
   3.1.1/3.2.0 line can't resolve it, and a node moving to 3.2.0 must publish again and hand out
   the new key.
8. Long calls are async by design, and `downloadToUrl`/`fetch` can block up to 30-60 s: do not call
   them on a UI thread or block it on events; hop to your own thread before calling back into the
   module (same rule as delivery).

## Gotchas & open questions

- **Installable from the catalog on Basecamp 0.4.2 since the 2026-12-15 index.** 0.4.2 installs a
  package under a Logos name only if Logos signed it. The 2026-12-11 index had only the unsigned
  `storage_module` and `storage_ui` 3.1.0, so the Storage app could not be installed there;
  `storage_module` 3.1.1 and `storage_ui` 3.2.0, the versions
  [logos-modules-release#167](https://github.com/logos-co/logos-modules-release/pull/167) pinned on
  2026-12-10, were published on 2026-12-14 signed with the current Logos key. `storage_module` 3.2.0
  followed on 2026-12-15, signed with the same key. `storage_ui` 3.2.0 needs
  Basecamp 0.4.0 or later (its backend is a core module). The bundled module was never affected.
  Read from the index, **not run**.
- **Names don't cross 3.1.1 and 3.2.0.** Until everyone upgrades, a name published from a node on
  the bundled 3.1.1 cannot be resolved from a node on 3.2.0, and the other way round, and upgrading
  drops the names a node published (see [Key flows](#key-flows)). Package downloads are not affected:
  the catalog's `logos:` URLs all carry dataset CIDs. The bundled downloader would resolve a name
  key there first
  ([storage_fetcher.cpp L346-L361](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/storage_fetcher.cpp#L346-L361)),
  so a catalog that switched to name keys would need every node on one version (code-derived).
- Shared state: one node per host. Your config is ignored if the downloader already ran `init`;
  your `init` rewrites `config.json` for every consumer in the host.
- `storage_ui` "Stop" destroys the shared context. The Basecamp 0.4.0 doctest
  [basecamp-storage-download](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/doctests/basecamp-storage-download.test.yaml)
  checks that the next install after such a stop starts the node again (`loadConfigOrDefault` →
  `init` → `start` on a fresh context) and still downloads over Logos Storage, and that with
  `storage_module` unloaded the install falls back to HTTPS (doctest-derived, not run here).
- A node stopped **without** `destroy()` (another module, a script) is a trap: the downloader's
  `init` then fails as "already initialised" and it calls `start()` on the stopped context, which
  the module's own rules say comes back broken (code-derived, unverified at runtime).
- `storage_ui` 3.2.0 still misreads a failed `init` as an attach (see [storage_ui](#storage_ui)).
- `storage_module` is not a reserved name in Basecamp 0.4.0: a catalog or third-party repository
  package named `storage_module` may replace the bundled one, signed by anyone or (today) by no one.
  Basecamp notes nothing it checks relies on it, and the downloader verifies each package's
  `rootHash` after the transfer, but the module holds the user's block store and serves files to the
  network.
- `uploadChunk(sessionId, chunk: tstr)` declares the chunk as text in the contract; the module
  passes the string's bytes to libstorage as-is. Whether arbitrary binary survives IPC intact is
  unverified, so prefer `uploadUrl` for binary data.
- `fetch` has no completion event; poll `exists(cid)`.
- `init`/`start` return bare `bool`; read `storage.log` in the persistence directory or the module's
  stderr for the reason.
- `storage_ui/docs/ui-guide.md` still tells users to forward UDP `9090` for discovery
  ([L9](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/docs/ui-guide.md#L9),
  [L50](https://github.com/logos-co/logos-storage-ui/blob/70fbec5c4e466420774840319933a793950c1c89/docs/ui-guide.md#L50));
  config v3 removed the discovery UDP port (`disc-port` dropped on migration,
  [cpp L715-L720](https://github.com/logos-co/logos-storage-module/blob/ecea43aed02afd33c30b13779d22c5e3d18b3936/src/storage_module_plugin.cpp#L715-L720)).
  Only TCP `listen-port` matters.
- A saved `codex.dev` network is erased by the v4 migration, leaving no `network` and no bootstrap
  nodes, so that node joins nothing until reconfigured; the downloader reads the missing
  `network` as `logos.test` (code-derived).
- Basecamp 0.4.0 and 0.4.1 bundle `logos-storage-module/v3.1.0` (`bded2b2`). 0.4.2 bundles 3.1.1
  (`4ec6b55`), which the catalog had from the 2026-12-15 index. The 2026-12-16 index has 3.2.0
  (`ecea43a`), so the catalog is now ahead of the bundled copy (see [Which copy runs](#which-copy-runs)).
