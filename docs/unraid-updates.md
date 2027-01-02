# Validated container updates

## 2027-01-02 fixed SolidCraft v0.80.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.80.0)
was fixed at efcae7182fcf1421e9bd59774c076fd3cf5ff350, after 5aa5a2321c2b3c37799ce69174d7ccbf438618ff.
Fork main was already an ancestor of codex/unraid-mcp-web.

The HTTP gateway preflights both CSV outputs of a bill of materials with welds
and both OBJ outputs of Save Mesh, with separate file revisions. It uses the
shared read gate for linked weld reports and confines desktop file listing,
folder creation during saves and the settings-backed weld library. Observer
snapshots isolate the upstream clearance, mesh, weld and joint state. The
Unraid build keeps symbol and unwind tables and omits DWARF.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/53190885587) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 51
focused gateway tests, kernel stub compilation, Clippy, licenses, and native
and drawing format folding. The local browser CAD build used a verified 24 GiB
container limit. Other local build stages kept their 12 GiB limits.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened public designs and saved drawing fixtures from formats 79 through
109 in format 110 while preserving the original files and embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.
Repeated handoffs from one public Workspace design opened separate browser copies.
The root CAD service worker passes /workspace and its subpaths through to the
server. Chromium verified authenticated Workspace API access and sign-in while
the worker controlled the origin, and verified offline CAD startup and updates.

Source f5d2d762ad45e0b84d4013cb6a192fef7c8c5544 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/53289257377).
Anonymous pulls of the source tag and latest matched at sha256:8033dda66919579ccaa9aac7010c9f2057ef7eb82f1937f19013c0044c562874.
The complete compressed linux/amd64 image layers total
388767888 bytes, compared with
370135091 bytes for v0.79.0.
Transfer archive solidcraft-unraid-upstream-efcae718-f5d2d762.tar has 388785152 bytes and SHA256 8bb8c2f3ffc9a93f1a70b13197f0c7a99e4212f1ca5354b9dab8f9631b03f9ed.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-31 fixed SolidCraft v0.79.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.79.0)
was fixed at 5aa5a2321c2b3c37799ce69174d7ccbf438618ff, after 9f5429a56d39794717010ffa9141cbd9dfb0bf26.
Fork main was already an ancestor of codex/unraid-mcp-web.

The HTTP gateway preflights the motor report and every parameter-variant mesh
export against the selected project and each output's own revision. It refuses
filename-derived STEP part exports and desktop file lock administration. Observer
snapshots isolate the upstream measurement and contact caches. The Unraid build
keeps symbol and unwind tables and omits DWARF.
The CADIR model dependency requires Rust 1.100 or newer. Local and GitHub
container builds use the upstream Rust 1.100.1 on its verified Bookworm base.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/52990460348) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 51
focused gateway tests, kernel stub compilation, Clippy, licenses, and native
and drawing format folding. The local browser CAD build used a verified 24 GiB
container limit. Other local build stages kept their 12 GiB limits.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened public designs and saved drawing fixtures from formats 79 through
107 in format 109 while preserving the original files and embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.
Repeated handoffs from one public Workspace design opened separate browser copies.
The root CAD service worker passes /workspace and its subpaths through to the
server. Chromium verified authenticated Workspace API access and sign-in while
the worker controlled the origin, and verified offline CAD startup and updates.

Source e980b8b9a2a7c59cc117e9e9d75dda8fa8e2bb93 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/53047394555).
Anonymous pulls of the source tag and latest matched at sha256:4c3677b39940902cba2a9350255a7a3f9143f7d5c744df1d93b5abd7ced2ff94.
The complete compressed linux/amd64 image layers total
370135091 bytes, compared with
371792068 bytes for v0.77.0.
Transfer archive solidcraft-unraid-upstream-5aa5a232-e980b8b9.tar has 370152448 bytes and SHA256 9a3544bd6cbf5fad68ea24b873ffbb3a5d274e57b984fa4bb5f7a6117edf7437.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-30 fixed SolidCraft v0.77.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.77.0)
was fixed at 9f5429a56d39794717010ffa9141cbd9dfb0bf26, after 3aa20ac35a1bfc89460ce4aa8a596d3f2159d798.
Fork main was already an ancestor of codex/unraid-mcp-web.

The HTTP gateway confines file-backed frame profiles to the selected project
and acquires a shared file lease for inspection, creation and redefinition.
Inline profiles keep working. Existing explicit export paths remain protected
by their file revisions. The Unraid Linux build keeps symbol and unwind tables
while omitting DWARF. The deployed executables matched the inspected files.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/52525884019) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 49
focused gateway tests, kernel stub compilation, Clippy, licenses, and native
and drawing format folding. The local browser CAD build used a verified 24 GiB
container limit. Other local build stages kept their 12 GiB limits.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened public designs and saved drawing fixtures from formats 79 through
105 in format 107 while preserving the original files and embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.
Repeated handoffs from one public Workspace design opened separate browser copies.
The root CAD service worker passes /workspace and its subpaths through to the
server. Chromium verified authenticated Workspace API access and sign-in while
the worker controlled the origin, and verified offline CAD startup and updates.

Source ed8548bc4a515c99bccef7b79ad4537bfc3da22c passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/52736859121).
Anonymous pulls of the source tag and latest matched at sha256:669bdd7ed64463dba962d5256a8225da86c13f3754642b34f8bf61a3657d4345.
The complete compressed linux/amd64 image layers total
371792068 bytes, compared with
369378251 bytes for v0.76.0.
Transfer archive solidcraft-unraid-upstream-9f5429a5-ed8548bc.tar has 371809792 bytes and SHA256 5a791362a4666ab74e8097070babc068150cdd4af7b6cbd87f07882dd410912d.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-28 fixed SolidCraft v0.76.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.76.0)
was fixed at 3aa20ac35a1bfc89460ce4aa8a596d3f2159d798, after f355961653da90c08163d1dda071513226684859.
Fork main was already an ancestor of codex/unraid-mcp-web.

STEP and OSD exports retain one revision-checked destination. Nested OBJ exports
check both model and material file revisions. OSD opens as a new model. The HTTP
gateway keeps explicit drawing and sheet export destinations under its file guards.
The Unraid Linux build omits DWARF from its three native executables and
keeps symbol and unwind tables. The deployed copies matched the inspected files.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/52318087600) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 47
focused gateway tests, 12 observer tests, kernel stub compilation,
Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened public designs and saved format-79 through format-95 drawing
fixtures in format 105 while preserving the original files and embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.
Repeated handoffs from one public Workspace design opened separate browser copies.
The root CAD service worker passes /workspace and its subpaths through to the
server. Chromium verified authenticated Workspace API access and sign-in while
the worker controlled the origin, and verified offline CAD startup and updates.

Source 5ce6320794d4cdcfbde7dff5cb2eb77aca67ceec passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/52515695446).
Anonymous pulls of the source tag and latest matched at sha256:6e5f2bd3009a9b3adf8ee0a208bd7f749b684fdb149b7d2dbce183fac273df08.
The complete compressed linux/amd64 image layers total
369378251 bytes, compared with
316479444 bytes for v0.67.1.
Transfer archive solidcraft-unraid-upstream-3aa20ac3-5ce63207.tar has 369395712 bytes and SHA256 ae10d442562df2e61ed26e0a417fe29f19d0feadb14126bc3c3fa6d92d894282.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-18 fixed SolidCraft v0.67.1 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.67.1)
was fixed at f355961653da90c08163d1dda071513226684859, after 6cadd4bc4ecbb1de6221fe4bfca0c13580e90b8d.
Fork main was already an ancestor of codex/unraid-mcp-web.

STEP exports retain one revision-checked destination. Nested OBJ exports check
both the model and material file revisions. Use inline batches over HTTP because
the gateway needs to check every output path and revision before writing.
The Unraid Linux build omits DWARF from its three native executables and
keeps symbol and unwind tables. The deployed copies matched the inspected files.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/50166499736) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 47
focused gateway tests, observer cache tests, kernel stub compilation,
Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened public designs and saved format-79 through format-93 drawing
fixtures in format 95 while preserving the original files and embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.
The root CAD service worker passes /workspace and its subpaths through to the
server. Chromium verified authenticated Workspace API access and sign-in while
the worker controlled the origin, and verified offline CAD startup and updates.

Source 65f821008ecb5ef65ca8b22c7565418c01fecf97 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/50292640312).
Anonymous pulls of the source tag and latest matched at sha256:63eb83996cef9ce28cae9f30ba38f02b9477474e11feb60cb6c1bd424147a4b7.
The complete compressed linux/amd64 image layers total
316479444 bytes, compared with
660075319 bytes for v0.66.0.
Transfer archive solidcraft-unraid-upstream-f3559616-65f82100.tar has 316496896 bytes and SHA256 b1d2cee26be215042b17f8e163ca7050e10f3fb0c1df3a5c88bff23fec7c54c9.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-16 fixed SolidCraft v0.66.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.66.0)
was fixed at 6cadd4bc4ecbb1de6221fe4bfca0c13580e90b8d, after 21255f2de0b0f88dd3c46a7cec46fe42fcbf8677.
Fork main was already an ancestor of codex/unraid-mcp-web.

STEP product grouping retains one explicit, revision-checked destination.
Flat DXF and SVG exporters still use their explicit destinations. The gateway
preserves separate OBJ file revisions and the existing Workspace source checks.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/49688963775) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 47
focused gateway tests, five observer cache tests, desktop and kernel stub compilation,
Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design, wrote and reopened explicit part and
assembly files, and preserved a format-79 drawing's PNG bytes in format 93. It also reopened and saved format-81, format-84, format-86, format-88, format-90, format-91 and format-92 drawings without changing their source bytes or embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.
The browser API waits for stored designs before accepting file commands. Chromium
reopened a saved design with its camera restored immediately after startup.
Chromium also confirmed a kept build can finish startup in a background tab while
another tab updates the app.


Source c436e6061875735b7a56e985adb32c2bc2c5d218 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/49809999771).
Anonymous pulls of the source tag and latest matched at sha256:f8ff42a7633f4ef0a4bb87940aec89720e7ad1343babc4051fa8a55a6eb60b1c.
Transfer archive solidcraft-unraid-upstream-6cadd4bc-c436e606.tar has 660092416 bytes and SHA256 6d6d96b1c9e7ce605fb566d4e6168dfed95248752bd01cc25cb544ad64edd9ca.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-15 fixed SolidCraft v0.65.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.65.0)
was fixed at 21255f2de0b0f88dd3c46a7cec46fe42fcbf8677, after 40189b920eb77d274d3266567b6ee34d5688bbdd.
Fork main was already an ancestor of codex/unraid-mcp-web.

OBJ exports use separate strong revisions for the mesh and its material file.
Only a final .obj is replaced by .mtl; a dotted custom name retains its suffix.
Network saves still suppress sibling exports. Desktop sends and library transfers
remain unavailable through the gateway. Linked-design imports and metadata retain
the project-relative source gate. The observer copies completed display values but
does not share the editor's in-flight mesh or plan state.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/49433448963) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 47
focused gateway tests, five observer cache tests, desktop and kernel stub compilation,
Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design, wrote and reopened explicit part and
assembly files, and preserved a format-79 drawing's PNG bytes in format 92. It also reopened and saved format-81, format-84, format-86, format-88, format-90 and format-91 drawings without changing their source bytes or embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.


Source f175eb3e0381e741714ff78c4c8aa79edbd83abd passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/49536465290).
Anonymous pulls of the source tag and latest matched at sha256:46a7ce23cda609188001cb700b553be40adb5eee60de1b59e17d528efb2db81d.
Transfer archive solidcraft-unraid-upstream-21255f2d-f175eb3e.tar has 655161856 bytes and SHA256 f828329b83c00b1172d5652e2104c89760403190d678ebbbcb71a98f04b77358.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-14 fixed SolidCraft v0.64.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.64.0)
was fixed at 40189b920eb77d274d3266567b6ee34d5688bbdd, after a8963a17ddf41e81559a14cb9f3a0e886ea1b79e.
Fork main was already an ancestor of codex/unraid-mcp-web.

The gateway keeps explicit project-relative destination checks for face DXF
exports. Inline DXF does not write a file. Mesh and modelled-thread export
options preserve the existing output paths and revisions. The multi-file split
STEP route remains desktop-only. New 3D DXF import options keep the explicit
source confined to the selected project, and the drawing print sheet filter does
not alter the single PDF output path.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/49191540149) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 47
focused gateway tests, Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design, wrote and reopened explicit part and
assembly files, and preserved a format-79 drawing's PNG bytes in format 91. It also reopened and saved format-81, format-84, format-86, format-88 and format-90 drawings without changing their source bytes or embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.


Source 8b8495782050c35c645b07d4bdac9fd0a2527c5c passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/49273236871).
Anonymous pulls of the source tag and latest matched at sha256:474ad6c769d9ed5c76f031cbe544631274119b68a7432d0cada97a7942083106.
Transfer archive solidcraft-unraid-upstream-40189b92-8b849578.tar has 648492032 bytes and SHA256 9d70ad95a876bfe5b585dcafc68fff88e68037cd6b89b0c07f141af318511eb3.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-13 fixed SolidCraft v0.63.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.63.0)
was fixed at a8963a17ddf41e81559a14cb9f3a0e886ea1b79e. The previous published snapshot was
4779e45a4dc7e81bded1b43a708281fc55cd3988. Fork main was already an ancestor of
codex/unraid-mcp-web.

The fork retains legacy SolidCraft/SolveCraft design names alongside native part
and assembly files. The network gateway keeps its single project-bound session.
It refuses desktop tab selection, standalone linked-drawing opens and writes, and
derived part-file outputs that cannot satisfy its existing revision preflight.
Normal embedded drawings and explicit project-relative saves remain available.
The gateway preflights the actual SCDWGT template path, including conversion
from previous JSON or SCDWG template destinations. The gateway refuses review markup sidecars until their set, lock and attached pictures can be checked together. Linked-design metadata and cached digests remain inside the project file scope.
Weld file import shares the read gate and weld file export requires the actual
output's revision for overwrites. Standalone drawing-template import remains
desktop-only because it creates an SCDWG, including from a legacy JSON name.
Create-only drawing export still preflights the same single output and never
replaces an existing drawing, even when given its exact revision.
Network save, save-as and their normalized batch aliases suppress inherited
automatic side exports. Explicit requests for side exports are rejected before
dispatch. Separate project-relative exports retain their existing checks.
Desktop library commands are not available through the network gateway because
they can read or write outside the selected project's file scope. The additional
persistent STEP face names retain the explicitly revision-checked output path.
The superseded uncommitted v0.62.0 candidate was preserved before integrating
this stable successor directly into the same branch.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/49052681874) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 47
focused gateway tests, Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design, wrote and reopened explicit part and
assembly files, and preserved a format-79 drawing's PNG bytes in format 90. It also reopened and saved format-81, format-84, format-86 and format-88 drawings without changing their source bytes or embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.


The first [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/49100122176)
reached its 180-minute limit while exporting the built image. Source 59d33afbbcf73ff4399ce08c274fa09442f57ea4
changed only the workflow job timeout to 240 minutes and passed the
[container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/49154436108) without changing the locally tested application.
Anonymous pulls of the source tag and latest matched at sha256:e8678fc84250a5909fa88b34747893ed995cdf92f797a14deca0c29c84a77fa5.
Transfer archive solidcraft-unraid-upstream-a8963a17-59d33afb.tar has 642466304 bytes and SHA256 2694fc5ec56c6e9977090a61fda3e989e4571c8e52ff8fd04ad658db512fc6fe.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-11 fixed SolidCraft v0.61.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.61.0)
was fixed at 4779e45a4dc7e81bded1b43a708281fc55cd3988. The previous published snapshot was
17e13cd392b799721afaeaba5286c18bff01d9ea. Fork main was already an ancestor of
codex/unraid-mcp-web.

The fork retains legacy SolidCraft/SolveCraft design names alongside native part
and assembly files. The network gateway keeps its single project-bound session.
It refuses desktop tab selection, standalone linked-drawing opens and writes, and
derived part-file outputs that cannot satisfy its existing revision preflight.
Normal embedded drawings and explicit project-relative saves remain available.
The gateway preflights the actual SCDWGT template path, including conversion
from previous JSON or SCDWG template destinations. The gateway refuses review markup sidecars until their set, lock and attached pictures can be checked together. Linked-design metadata and cached digests remain inside the project file scope.
Weld file import shares the read gate and weld file export requires the actual
output's revision for overwrites. Standalone drawing-template import remains
desktop-only because it creates an SCDWG, including from a legacy JSON name.
Create-only drawing export still preflights the same single output and never
replaces an existing drawing, even when given its exact revision.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/48721912525) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 46
focused gateway tests, Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design, wrote and reopened explicit part and
assembly files, and preserved a format-79 drawing's PNG bytes in format 88. It also reopened and saved format-81, format-84 and format-86 drawings without changing their source bytes or embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.


Source f80a7921ce6cc9602dc464004fd9d195092ff12f passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/48787509712).
Anonymous pulls of the source tag and latest matched at sha256:02558a2de3321b87342d55ed00b76857c3e12d6665edaef89bb56a3e0dbd3882.
Transfer archive solidcraft-unraid-upstream-4779e45a-f80a7921.tar has 577314304 bytes and SHA256 6bf33c57a17ba39efb74a3bd16d20950676a3a86947444555e80f33230b87a57.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-10 fixed SolidCraft v0.60.1 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.60.1)
was fixed at 17e13cd392b799721afaeaba5286c18bff01d9ea. The previous published snapshot was
dcf6dfae2d2c80fe56782ec9d6144997557ce6ff. Fork main was already an ancestor of
codex/unraid-mcp-web.

The fork retains legacy SolidCraft/SolveCraft design names alongside native part
and assembly files. The network gateway keeps its single project-bound session.
It refuses desktop tab selection, standalone linked-drawing opens and writes, and
derived part-file outputs that cannot satisfy its existing revision preflight.
Normal embedded drawings and explicit project-relative saves remain available.
The gateway preflights the actual SCDWGT template path, including conversion
from previous JSON or SCDWG template destinations. The gateway refuses review markup sidecars until their set, lock and attached pictures can be checked together. Linked-design metadata and cached digests remain inside the project file scope.
Weld file import shares the read gate and weld file export requires the actual
output's revision for overwrites. Standalone drawing-template import remains
desktop-only because it creates an SCDWG, including from a legacy JSON name.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/48494522767) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 45
focused gateway tests, Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design, wrote and reopened explicit part and
assembly files, and preserved a format-79 drawing's PNG bytes in format 86. It also reopened and saved format-81 and format-84 drawings without changing their source bytes or embedded PNGs.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.


Source 4faef44cf4d3dc7741550b150d555e7aaa444dbc passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/48549703571).
Anonymous pulls of the source tag and latest matched at sha256:283026a7693eadbe7cf592a333a7200055e1c80e62fcfba88c4d1e6c931cbe7e.
Transfer archive solidcraft-unraid-upstream-17e13cd3-4faef44c.tar has 573183488 bytes and SHA256 45bde66154f133b903d0a95d243f996823b2edb91695f50714223bd45624436c.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-09 fixed SolidCraft v0.59.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.59.0)
was fixed at dcf6dfae2d2c80fe56782ec9d6144997557ce6ff. The previous published snapshot was
4fffc659fa863c423ea3cf761cbdd80fe0822d9f. Fork main was already an ancestor of
codex/unraid-mcp-web.

The fork retains legacy SolidCraft/SolveCraft design names alongside native part
and assembly files. The network gateway keeps its single project-bound session.
It refuses desktop tab selection, standalone linked-drawing opens and writes, and
derived part-file outputs that cannot satisfy its existing revision preflight.
Normal embedded drawings and explicit project-relative saves remain available.
The gateway preflights the actual SCDWGT template path, including conversion
from previous JSON or SCDWG template destinations. The gateway refuses review markup sidecars until their set, lock and attached pictures can be checked together. Linked-design metadata and cached digests remain inside the project file scope.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/48178988909) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 44
focused gateway tests, Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design, wrote and reopened explicit part and
assembly files, and preserved a format-79 drawing's PNG bytes in format 84. It also reopened and saved the prior format-81 pending drawing without changing the source or its embedded PNG.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.


Source fe7827e6f7d495348e886753e10b1f3bffe7d63f passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/48303641508).
Anonymous pulls of the source tag and latest matched at sha256:fbece28c156484221f99f9b66479e3462d3ecc3f463aa868f4fa463651486a97.
Transfer archive solidcraft-unraid-upstream-dcf6dfae-fe7827e6.tar has 561157632 bytes and SHA256 00d83bf56c1fa051d3107aa767ad709db3d345245b11cde7e22bec9de1e2320a.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-08 fixed SolidCraft v0.58.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.58.0)
was fixed at 4fffc659fa863c423ea3cf761cbdd80fe0822d9f. The previous published snapshot was
9082bdfef0073346e35d19725976fed1b00f9495. Fork main was already an ancestor of
codex/unraid-mcp-web.

The fork retains legacy SolidCraft/SolveCraft design names alongside native part
and assembly files. The network gateway keeps its single project-bound session.
It refuses desktop tab selection, standalone linked-drawing opens and writes, and
derived part-file outputs that cannot satisfy its existing revision preflight.
Normal embedded drawings and explicit project-relative saves remain available.
The gateway preflights the actual SCDWGT template path, including conversion
from previous JSON or SCDWG template destinations. The gateway refuses review markup sidecars until their set, lock and attached pictures can be checked together. Linked-design metadata and cached digests remain inside the project file scope.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/47934424971) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 44
focused gateway tests, Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design, wrote and reopened explicit part and
assembly files, and preserved a format-79 drawing's PNG bytes in format 81. It also reopened the prior format-81 pending drawing after its migration was folded.
Chromium verified all six Workspace languages before and after sign-in, fallback,
remembered selection, keyboard controls, offline CAD and the separate CAD window.


Source 2252a193e2855c2e9ac5abedc15dbf992785c07c passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/48060201771).
Anonymous pulls of the source tag and latest matched at sha256:a1ba6bb7bcff042223661529658e01d39c4521712f4c6a4c74b1192d71d67379.
Transfer archive solidcraft-unraid-upstream-4fffc659-2252a193.tar has 555239936 bytes and SHA256 02cd11269f6fb0e8904e09fd84cdbc817ae099009808d4458263536293e011b1.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. The local Compose service was then stopped and retained. Two
validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-06 fixed SolidCraft v0.56.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.56.0)
was fixed at 9082bdfef0073346e35d19725976fed1b00f9495. The previous published snapshot was
021f71592a29056834e713a49926b41980b15825. Fork main was already an ancestor of
codex/unraid-mcp-web.

The fork retains linked-design confinement and the observer's separate session
caches while incorporating the upstream linked-body grouping and session changes.
Gateway reads for Verify Export are confined to the active project, and the
stamped STEP is a single revision-checked output.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/47538593937) passed. The release
workflow also passed Linux x86_64 and Web (wasm). Local validation covered 35
focused gateway tests, Clippy, licenses, and native and drawing format folding.
The isolated candidate passed authenticated MCP, independent sessions, Workspace
file revisions, uploads, delete/ZIP, observer, login and restart checks. The MCP
SDK reopened a public format-64 design and preserved a format-78 drawing's PNG
bytes in format 79. Chromium verified all six Workspace languages before and after
sign-in, fallback, remembered selection, keyboard controls, offline CAD and the
separate CAD window.


Source a1943639485a206367c71f2f5075bef813ebb8e0 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/47647669084).
Anonymous pulls of the source tag and latest matched at sha256:bbb6af6179737a2334cb8e04e6daa89065e3735411f1f787445366f987d276bc.
Transfer archive solidcraft-unraid-upstream-9082bdfe-a1943639.tar has 537889280 bytes and SHA256 4d2047d663e705db603cb52df17e1f55ac4263f1941ebd2a60c434f9a5779256.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. Two validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-05 fixed SolidCraft v0.55.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.55.0)
was fixed at 021f71592a29056834e713a49926b41980b15825. The previous published snapshot was
c8cf30aafdb524964e11f46a48bc2ccd4009da0f. Fork main was already an ancestor of
codex/unraid-mcp-web.

The HTTP gateway applies project confinement, the shared source-read lock and
per-file revisions to the new single-file Package command. Packaging leaves
the open design and source bytes intact. The gateway rejects implicit Save All,
desktop generator commands and desktop Assistant tools. The observer retains
separate tessellation, display bounds and section caches with upstream's shared
CPU/GPU plan representation.

The [exact upstream Docker workflow](https://github.com/tangency-labs/solidcraft/actions/runs/47409864464) passed. Its release
workflow also passed Linux x86_64 and Web (wasm). The unrelated ARM Flatpak
job could not download its SDK from Flathub (HTTP 503).
Local validation covered 83 focused Rust tests, Clippy, licenses, and native
and drawing format folding. The isolated candidate passed authenticated MCP,
independent sessions, Workspace file revisions, uploads, delete/ZIP, observer,
login and restart checks. The MCP SDK reopened a public format-64 design and
preserved a format-77 drawing's PNG bytes in format 78. Chromium verified all
six Workspace languages before and after sign-in, fallback, remembered selection,
keyboard controls, offline CAD and the separate CAD window.


Source ac1ded878ec3ef7be6489e2549f3ba9ccb0621c8 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/47541282978).
Anonymous pulls of the source tag and latest matched at sha256:2f2015ef8fc76a35577e7a439f5448ea2066c2e75a8ce861160c5a789189bf70.
Transfer archive solidcraft-unraid-upstream-021f7159-ac1ded87.tar has 533085184 bytes and SHA256 ef09649b45d2d62bf1def3963c8da5891ad376e757276b0916153f2c89117241.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. Two validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-03 fixed SolidCraft v0.54.1 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.54.1)
was fixed at c8cf30aafdb524964e11f46a48bc2ccd4009da0f. The previous published snapshot was
3e72c48cab23928618506027d7832d0477d56b56. Fork main was already an ancestor of
codex/unraid-mcp-web.

The Workspace language selector is available on the sign-in page and stays set
after sign-in and reload. The six Workspace languages include French, Spanish
and Catalan. The independent browser CAD app keeps its own language setting.
Motion load case CSV and APNG rendering use the existing project and revision
checks. The gateway rejects rendering modes that generate unbounded output paths.

The [exact upstream release workflow](https://github.com/tangency-labs/solidcraft/actions/runs/46950447125) passed. Local validation
covered 77 focused Rust tests, Clippy, licenses, and native and drawing format
folding. The isolated candidate passed authenticated MCP, independent sessions,
Workspace file revisions, uploads, delete/ZIP, observer, login and restart checks.
The MCP SDK reopened a public format-64 design. A format-76 drawing round trip
preserved its referenced PNG bytes in format 77. Chromium verified all six
languages before and after sign-in, fallback, remembered selection, footer
labels, a localized sign-in failure, keyboard controls, offline CAD and the
separate CAD window.


Source 298086798ecb1dc92121b1a12163f26e90f81068 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/47108574546).
Anonymous pulls of the source tag and latest matched at sha256:3d9d5960fb55e06dde6f667d87b182229f913ee5479cb67eaee9924067ce1cc2.
Transfer archive solidcraft-unraid-upstream-c8cf30aa-29808679.tar has 492841984 bytes and SHA256 7a1b2557b6792723070f29d93773e175c71299d2433b069866a73663f9565b7e.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. Two validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-12-02 fixed SolidCraft v0.53.0 release

The [stable upstream release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.53.0)
was fixed at 3e72c48cab23928618506027d7832d0477d56b56. The previous published snapshot was
a5ef51f39270f206eb73cacece05663dc6cb1b1b. Fork main was already an ancestor of
codex/unraid-mcp-web.

The HTTP gateway consumes bounded resource notifications while waiting for the
matching worker reply. Typed and batched commands use the same path and revision
checks. Motion CSV and blended-form exports remain confined to the selected
project. The HTTP gateway excludes STEP splitting, which computes output paths
during execution.

The [exact upstream release workflow](https://github.com/tangency-labs/solidcraft/actions/runs/46480024479) passed. Local validation
covered 61 focused Rust tests, Clippy, licenses, and native and drawing format
folding. The isolated candidate passed authenticated MCP, independent sessions,
Workspace file revisions, uploads, delete/ZIP, observer, login and restart checks.
The MCP SDK reopened a public format-64 design and preserved its parameters.
The format-71 drawing round trip preserved its referenced PNG bytes. Chromium
verified offline CAD, the separate window, keyboard controls, all three Workspace
languages, fallback, remembered selection and their footer labels.

Source c8a0396868fd072d9f73c9104dc21c94434418c1 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/46852194913).
Anonymous pulls of the source tag and latest matched at sha256:766a1db81c7452766c1d8bab8990b070dc565b585e76338f6ea941507ee21fb1.
Transfer archive solidcraft-unraid-upstream-3e72c48c-c8a03968.tar has 482485248 bytes and SHA256 5e9b20f1aa0a44f6a19205bb1bd390bec0e478385985e8180de84fe98cace4e3.
The public template and icon required no catalog changes.

The local development instance kept its volume, token, port, origins and limits.
Health, authenticated MCP, the browser and read-only design reopen passed after
replacement. Two validated transfer archives, rollback, private backups, caches,
toolchains and data volumes remain.

## 2026-11-27 fixed SolidCraft snapshot

Selected a5ef51f39270f206eb73cacece05663dc6cb1b1b once, 5,923 commits after 447d683e, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/bherbruck/solidcraft)
for application features and changes.

The HTTP gateway confines sheet profile inputs and STL-to-STEP conversion paths.
Sketch SVG and cope DXF output use the shared file revision check. Multi-file exports
and desktop plugins stay outside the HTTP gateway. The observer keeps separate mutable
display caches. Browser CAD omits usage statistics and the DWARF data discarded during
packaging. Public format-64 designs reopened at 24,000 mm³. The format-71 round trip
preserved parameters and the drawing's original PNG bytes.

[Exact upstream CI](https://github.com/bherbruck/solidcraft/actions/runs/45964712637)
recorded 25,628 native passes, 19 known failures and no new regression. Local checks
covered 42 gateway tests, 12 focused observer and GLSL tests, Clippy, licenses and
format folding. The disposable container passed Workspace authentication, file
revision and transfer checks, session isolation, upload, ZIP and restart persistence.
Chromium confirmed independent browser CAD, offline startup, three Workspace
languages, keyboard access, remembered selection and the footer.

Source 2823fd136df7b3c3efca7a83b8f55dec779a7637 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/46030170687).
Anonymous pulls of the source tag and latest matched at sha256:055c921defe5f7ba4f565b5232de7b51477b051ba8039fe449134397790698e0.
Transfer archive solidcraft-unraid-upstream-a5ef51f3-2823fd13.tar has 450094080 bytes and SHA256 80859bb8ea1e979be1cced975e7613f134ec3680325c6ce461d6f79cca292364.
The public template and icon match their canonical copies.

The local development instance retained its data volume, token, origin settings, port
and security and resource limits. Health, authenticated MCP, the browser and read-only
reopen passed after replacement. Two archives, the rollback image, toolchains, volumes
and private backups remain.

## 2026-11-21 fixed SolidCraft snapshot

Selected 447d683e0e060772091d3638250da9f905d39396 once, 177 commits after 2132b0f2, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/tangency-labs/solidcraft)
for application features and changes.

The Unraid browser build omits usage statistics. Workspace handoff and cold model
caches for the read-only observer remain in place. Legacy drawing template names
are revision-checked against the actual .scdwg destination. Both supported template
inputs remain project-confined. Explicit comparison PNGs take the shared source-read
and individually checked output locks. The dedicated Compare Picture tool returns
its image from private scratch storage.

Public format-64 models reopened with volume and parameters preserved. Saving a
copy of the previous image-bearing drawing preserved the original PNG bytes and
indexed its binary parts in document metadata. Template save/apply, image comparison,
drawing PDF print and direct/batched output conflicts passed through the real MCP client.

The [exact upstream merge-queue CI](https://github.com/tangency-labs/solidcraft/actions/runs/44880432765)
passed. Its Native Linux job recorded 21,062 passes, 17 known failures and no new
regression. Four old failures were removed from the upstream expected-failure list.
The first compilation exposed the observer cache type change. The next hit the
build container memory limit while compiling the engine test executable. The
final focused run passed 197 selected tests at the original limit.
The engine suite was covered by exact upstream CI and the combined image's observer tests. The pre-commit fast checks, licence notices and format folding passed.
The isolated container passed MCP, session
and project isolation, authentication, Workspace file actions and restart persistence.
Chromium verified the independent CAD context and offline startup, all three Workspace
languages, remembered selection, keyboard control and the footer. The drawing
acceptance test used the documented PNG download path and verified identical
SVG, PNG and dimensions after reload.

Source c4b5c5e6a79de6d9147fb62fd0307b9064becd74 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/44901513528).
The commit tag and latest matched on anonymous pulls at digest sha256:c0f4bd2c91eb93eddedc9242d9a4309c2850f11afa467a1ad04cbb7916a91590.
Transfer archive solidcraft-unraid-upstream-447d683e-c4b5c5e6.tar has 393524736 bytes and
SHA256 303da9d23fd3d953a99589279b209c3c68ffaad6c24e95e038dc4a0faac04843. The public template and icon match the canonical files.

The local development instance retained its volume, token, origins, port and
security/resource settings. Health, authenticated MCP, browser assets and read-only
reopen passed after replacement. Verified obsolete resources were retired. Two archives,
the previous rollback image, toolchain caches, volumes and private backups remain.

## 2026-11-20 fixed SolidCraft snapshot

Selected 2132b0f2e5bca0e31daff8ed67cfa63cf15f8b55 once, 208 commits after 3c5936c7, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/tangency-labs/solidcraft)
for application features and changes.

The gateway rejects data-dependent SDF model-folder output in ordinary and typed
exports, including normalized batches, while retaining the single-file output
revision gates. Drawing PDF, DXF and Print output share the existing path,
source-read, transfer and strong-revision gates. PCD, ASC and E57 imports are
tracked as new unsaved designs. Direct and batched OpenUSD opens retain the new
geometry option. Workspace handoff honors the original opener's error result.
The runtime also ships the existing brand license alongside the other notices.

Public native formats 55 through 60 and 63 reopened at 24,000 mm³ with their source
bytes preserved. Format 64 round trips retained parameter expressions and values.
A public drawing made with the previous validated image migrated its embedded PNG
from the older record into referenced binary parts with identical original bytes.
Plain JSON refused binary-image loss. PCD/ASC scan round trips, exact OpenUSD
imports, single-file exports and direct/batched output conflicts passed.

The [exact upstream merge-queue CI](https://github.com/tangency-labs/solidcraft/actions/runs/44696162641) passed native Linux Clippy,
native, reference, doc, kernel and SolidCore checks. The native job reported
20,178 passes and 21 known failures with no regression. Local scoped
fork Clippy, format folding, notices and repository checks passed.
The combined local test compilation found a handoff fixture using the previous
serializer return type. The corrected cached retry passed 202 selected tests in
11.6 seconds. Both compilation attempts and the separate native/Wasm
build timings are recorded in the private build evidence.

The disposable candidate passed authentication, session/project isolation,
Workspace revisions, upload, file actions, live observation and restart checks.
Chromium verified independent browser CAD, offline behavior, all three Workspace
languages, local remembered language choice, keyboard control and a separate CAD
context with no opener.

Source efe8cc7b3af245134fad8f3d20d2d2775d222054 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/44716363986).
Commit-tag and latest anonymous pulls agree on Linux amd64 digest sha256:a538200ccf06402b9f86918ba5d5ec99cf6032dac7500cbb36382ee2c493d00a.
Transfer archive solidcraft-unraid-upstream-2132b0f2-efe8cc7b.tar has 386700800 bytes and
SHA256 f6fbc1333ee88bf49653b3d1989c85e785ceb87e3508d6926336298a922962df. The canonical catalog template and icon match their public copies.

The local development instance retained its volume, token, origins, port and
security/resource settings. Health, authenticated MCP, web, cookie login and a
read-only public-design reopen passed after replacement. Verified obsolete own
resources were retired. Two validated archives, a rollback image, toolchains,
data volumes and private backups remain available. Preserve the private backup
when rolling back designs saved in format 64.

## 2026-11-19 fixed SolidCraft snapshot

Selected 3c5936c72beb44c4dae97c725407f8ddaf2bf268 once, 203 commits after 6bb23d20, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/tangency-labs/solidcraft)
for application features and changes.

The merge preserves the fork's rules while following the upstream move of
development skills. Headless CLI quiet mode and stored-link confinement remain.
USD export takes the shared output revision gate for each encoding, including
batches. USD opens as a new unsaved design. SVG canvas file inputs use the shared
read gate. Desktop plugin, signing, import-library and recovery restrictions
remain in effect through HTTP.

Public models from formats 55 through 60 reopened at 24,000 mm³. The format-63
round trip preserved the model and original source bytes. USD exports in text,
binary and packaged encodings passed file protection and unsaved-open checks.
The public SVG canvas imported without external resource access. Preserve the
private backup for rollback after writing format 63.

The [exact upstream merge-queue CI](https://github.com/tangency-labs/solidcraft/actions/runs/44480476358) passed Linux Clippy, native, doc
and reference checks. Its native job reported 19,841 passes,
21 known failures and no new failures. Local
native/Wasm release builds, format folding, licenses and repository checks
passed. One grouped Rust test compilation took 1708.6 seconds
and 193 selected cases passed in 11.5 seconds.
Isolated container tests covered MCP authentication, session/project isolation,
Workspace revisions, upload, file actions, read-only observation and restart
persistence. Chromium verified browser CAD, offline support, the three Workspace
languages and the separate CAD context. Native, CAD web and Workspace release
builds took 1252, 3202
and 8 seconds.

Source 198fa714f072ace22e92c217a5805a19f9836e0e passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/44501084631).
Commit-tag and latest anonymous pulls agree on Linux amd64 digest sha256:f97f9e26096da63fedd32102b77dd69895b18049ceb0f71ffa3986b1f3ba414c.
Transfer archive solidcraft-unraid-upstream-3c5936c7-198fa714.tar has 382805504 bytes and
SHA256 e0180e377d70648b3da84e2dec0f11937f098620b3f9fd2c49df272652730287. The catalog template and icon stayed byte-identical.

The local development instance retained its volume, token, origins, port and
resource/security settings. Authentication, web, health and read-only public-model
reopen passed after replacement. Verified obsolete own resources were removed.
Two validated transfer archives, rollback, toolchains and private backups remain.

## 2026-11-18 fixed SolidCraft snapshot

Selected 6bb23d20ac742aaca819354d4bb95930186df48e once after 49efdea2 on codex/unraid-mcp-web. Fork main was
already an ancestor. See [SolidCraft upstream](https://github.com/tangency-labs/solidcraft)
for application features and changes.

The gateway protects SVG and PNG sheet exports and JSON template output with
the shared file revisions, including batches. Explicit drawing inputs are
confined to the selected project. The gateway excludes dynamic plugin tools.
The live observer carries the upstream section planes into its detached display
copy. Browser CAD keeps pointer state when focus moves between elements.

Public designs from formats 55 through 59 opened at 24,000 mm³. The format-60
round trip preserved the volume and the original file bytes. DXF opens as an
unsaved design. Keep the private backup for rollback after writing format 60.

The [exact upstream merge-queue CI](https://github.com/tangency-labs/solidcraft/actions/runs/44258107154) passed Linux Clippy, doc,
reference and Wasm checks. Its native job recorded 19,433
passes, 21 known failures and no new failures.
The local fork recorded 188 passing cases in 10.5
seconds from one grouped test selection. The first compilation exposed two
observer fixture initializers that needed the upstream BOM field. The completed
retry reused the first run's artifacts and compiled in 28.4
seconds. The fixture-only change left the already tested production code intact.
The disposable container passed Workspace,
MCP authentication and isolation, revisions, upload, observer and restart
checks. Chromium verified offline CAD, language selection and a separate CAD
context. Native, CAD web and Workspace builds took 1073,
1777 and 8
seconds. The catalog XML and icon matched the public copies.

Source 1230e49099f147c11e85303a0092c99b5a9d515a passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/44282106927).
The immutable tag and latest were pulled anonymously and agree on Linux amd64
digest sha256:623bb2f20ce5e344f655bbf559eef3bc1d7ba3e1e9d2e1f05336fcfe3ec33c6f. Transfer archive solidcraft-unraid-upstream-6bb23d20-1230e490.tar
(366696960 bytes, SHA256 0aeb7cb0b59da00a3cefc743d5a1aa6fbdc0961d95b04c40be327729b36824aa).

The development instance retained its volume, token and settings and reopened
the public sample read-only. Two validated archives, the rollback image and
private backups remain.

## 2026-11-17 fixed 0.44.0 snapshot

Selected 49efdea291cee2a3c898edf6edd1df6248a310c4 once, 258 commits after df92feda, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/tangency-labs/solidcraft)
for application features and changes.

The first isolated candidate refused the oldest filename extension. The fork
restores the design alias, browser recovery and preference fallbacks, and retains
the legacy CLI binary and MCP resource URIs. The new version tool reports the headless
build through HTTP MCP. The gateway refuses desktop file copying, moving,
trashing, plugin imports and Gerber set scans before direct and batch dispatch.
Workspace confirmation, file gates and independent browser CAD stay available.
The merge retained the fork's native macOS source boundary, incorporated the
upstream mirror and ribbon behavior, and regenerated the shipped licence notices.

Public designs from formats 55 through 58 opened at 24,000 mm³. The format-59
round trip preserved the model and the bytes of the older test files. DXF
revision protection and opening a DXF as an unsaved design passed. Preserve the
backup before rolling back from a format-59 save.

The [exact upstream merge-queue CI](https://github.com/tangency-labs/solidcraft/actions/runs/44035066901) passed Linux Clippy, doc,
reference and Wasm checks. Its native job recorded 17,484 passing cases and 13
known failures. The local fork compiled selected Rust test targets once in
1280.0 seconds and ran 184 passing cases in
11.1 seconds. The disposable worker once hit a transient
file-busy error at process launch. Its exact case and all nine session tests
passed when run serially. Browser CAD, Workspace, MCP authentication,
isolation, revisions, upload, observer and restart checks passed against the
disposable container. Chromium also verified offline CAD, all Workspace
languages and the separate CAD context. Native, CAD web and Workspace builds took
660, 1229 and
4 seconds. The catalog XML and icon
matched the public versions.

Source 45708719726dee0916388a5807e6124ad7c4875e passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/44063005082).
The immutable tag and latest were pulled anonymously and agree on Linux amd64
digest sha256:ba2d3e2b88b158b47040364c2effcfb3acc1c5835fa3eed3fa73b7f23c7d29a7. Transfer archive solidcraft-unraid-upstream-49efdea2-45708719.tar
(327653888 bytes, SHA256 38a88a5338b905bcc25b0c201e726e790177caf5d751343d902bacd25f812df5).

The development instance retained its volume, token and settings and reopened
the public sample read-only. Obsolete owned build resources were removed.
Two validated archives, the rollback image and private backups remain.

## 2026-11-16 fixed 0.43.0 snapshot

Selected df92feda8992762c18312f52ed0ddd6f251be919 once, 226 commits after c71236a4, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/tangency-labs/solidcraft)
for application features and changes.

The merge keeps LF rules for the container tool installer and adopts the upstream
LF rule for WAT fixtures. The Windows move preference uses the vendored winit
adapter without restoring the native frame APIs removed by this fork. The
gateway rejects desktop issue reporting before a direct or batch worker call.

Public designs from formats 55, 56 and 57 opened at 24,000 mm³. Format-58
round-trip and format-fold checks passed, and older source bytes were preserved.
The gateway checked revision-protected DXF and GLB output and opened the DXF as
a new unsaved drawing. Take the pre-update backup into account when rolling back
after saving format 58.

The [exact upstream CI](https://github.com/tangency-labs/solidcraft/actions/runs/43828080683) passed the selected checks. Local
bounded CI ran 116 native test binaries in
4885.5 seconds, with 13 failures on
the upstream known-failure list and no new failures. Wasm and doc checks passed.
Native release, browser CAD and Workspace builds took
920, 1433 and
8 seconds. Isolated MCP, Workspace,
file actions, observer, upload and restart proofs passed. Chromium verified
offline CAD, Workspace languages and a separate CAD browsing context.
The catalog template and original icon stayed unchanged.

Source 9a38f34610624bebf41c769d0e589c1d12841b87 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/43855015366).
The immutable tag and latest were pulled anonymously and agree on Linux amd64
digest sha256:d540fd669508eeac5fd51cfa1f96f22f79a2fb88f558f0f5614ed191f1484807. Transfer archive solidcraft-unraid-upstream-df92feda-9a38f346.tar
(318141440 bytes, SHA256 2227b7f6652b58abe5a93e165701db52f088e0eaad080985fb219c284581b3d4).

The development instance retained its volume, token and settings and reopened
the public sample read-only. Obsolete owned build resources were removed.
Two validated archives, the rollback image and private backups remain.

## 2026-11-15 fixed 0.42.0 snapshot

Selected c71236a40de9f36713194df624663a252d0f71a3 once, 179 commits after 5a986bf6, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/bherbruck/solidcraft)
for application features and changes.

The headless CLI retains quiet gateway operation and accepts the new
`--require-allow-path` option. The gateway retains its existing project-scoped
reads and revision-checked writes, and refuses desktop plugin administration,
including removal. The upstream CLI changes were checked with a usable and an
unavailable disposable folder, without emitting the latter path in quiet mode.

Browser CAD keeps mouse-button state when focus moves between the canvas and
its hidden text input. The first Chromium check caught a regression from using
the native window recovery in the browser. The browser's existing tracker
now owns this recovery and still clears the buttons on real window blur.
The public format-55 and format-56 designs opened at 24,000 mm³. A separate
format-57 copy reopened at the same volume, and prior files remained byte-identical.
The migration proof checked all five pending format changes and linked cosmetic
threads. Keep the pre-update backup when rolling back after saving format 57.

The fixed generated commit skipped upstream CI. Its immediate source parent
passed [merge-queue CI](https://github.com/bherbruck/solidcraft/actions/runs/43689304129).
The [generator workflow](https://github.com/bherbruck/solidcraft/actions/runs/43694302676)
produced the selected commit. An earlier [nightly run](https://github.com/bherbruck/solidcraft/actions/runs/43685535184)
failed in 15 matrix shards. Its 106 failed action keys all occurred in the
previously recorded nightly, with changed messages for eight of them.
Repository formatting, attribution, licences, layering, Clippy, Wasm and doc
tests passed. The unbounded native runner reached the test container's process
limit, so the affected cases and six blocked test binaries were repeated with
bounded concurrency. The retry ran 368 tests, with 355
passing and 13 matching the upstream known-failure
list. The Windows-checkout plugin fixture now normalizes line endings before
editing the test input, and the egui control guards apply to the egui apps.
Those three cases passed after correction. The isolated fork checks covered the
merged code.
The fork ran one grouped Cargo test compilation
in 971.4 seconds and 163 passing test
executions in 6.2 seconds. Native release, browser CAD and
Workspace builds took 912,
1355 and 5
seconds. Only the browser and Workspace artifacts were rebuilt after the focus fix.
MCP, Workspace, project, upload, observer, ZIP and restart checks passed
on a fresh test volume. Chromium verified browser CAD, offline support, all three
Workspace locales and the separate CAD browsing context. The catalog template
and icon stayed unchanged.

Source 6b57e015ca29c497e8f4838b40e148b0958f9279 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/43736986508).
The immutable tag and latest were pulled anonymously and agree on Linux amd64
digest sha256:6c3fb1f28dd76026070d16714d718c94e1f3112ada0886683d5e952952214022. Transfer archive solidcraft-unraid-upstream-c71236a4-6b57e015.tar
(313650688 bytes, SHA256 ba01158c7067e8f6eb7068408ee31c8e9a380cccbb20c00f1853d0548de2ca8e).

The development instance retained its volume, token and security settings and
reopened the public sample read-only. Obsolete owned build resources were retired.
Two validated archives, the rollback image and private backups remain.

## 2026-11-14 fixed 0.42.0 snapshot

Selected 5a986bf6bbd45829ab3710ce379249e46bcc7611 once, 218 commits after 7b90a309, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/bherbruck/solidcraft)
for application features and changes.

The HTTP gateway checks design provenance under the shared file gate. It
rejects desktop signing keys, settings profiles, signed saves and direct KiCad
opens that can resolve external components. Ordinary saves retain strong
revision checks. Existing single-file DXF writes keep revision checks and
multi-output DXF writes remain unavailable through the HTTP gateway.

The public format-55 and previous format-56 design opened at 24,000 mm³,
with unchanged original bytes. Writing and reopening a format-56 copy
also preserved the model. The upstream release folded the pending format
changes into format 56.

The exact upstream [merge-queue CI](https://github.com/bherbruck/solidcraft/actions/runs/43561200742)
passed the native, Clippy, repository, documentation, reference and Wasm
checks with the existing known-failure list. The exact [upstream nightly matrix](https://github.com/bherbruck/solidcraft/actions/runs/43566374408)
failed in 14 shards. The parsed failed action and error pairs also appeared
in the previous nightly runs 43246148448 and 43444442872.
The fork ran one grouped Cargo test compilation in 1270.7
seconds and 442 passing test executions in 168.4
seconds. Native release, browser CAD and Workspace builds took
997, 1474 and
8 seconds.
MCP, Workspace, project, upload, observer, ZIP and restart checks passed on
a fresh test volume. Chromium confirmed browser CAD, offline support,
all Workspace locales and the separate CAD browsing context.
The catalog template and icon stayed unchanged.

Source b6227a39c39ede4ecfdab22db656113e8c20b014 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/43580548578).
The immutable tag and latest were pulled anonymously and agree on Linux amd64
digest sha256:5177f6bada204fdb96a7bcff062dcbb348d30998fdf79b079d40af8f31a68244. Transfer archive solidcraft-unraid-upstream-5a986bf6-b6227a39.tar
(310222848 bytes, SHA256 b4f0aa984a146a7183514b352a42165018b1e56c11ae83a6d19fed15d77b3f70).

The development instance retained its volume, token and security settings and
reopened the public sample read-only. Obsolete owned build resources were retired.
Two validated archives, the rollback image and private backups remain.

## 2026-11-13 fixed 0.41.0 snapshot

Selected 7b90a309a2d61951cad8f4fd70f51fdedf3f5f52 once, 191 commits after 9fd103a0, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/tangency-labs/solidcraft)
for application features and changes.

HTTP MCP keeps its headless worker and private Workspace hooks after the upstream
backend split. The gateway rejects plugin inspection, installation, listing and
execution, and import-cache administration, including in inline batches. HTTP workers
disable the desktop import cache. The desktop and browser command boundaries stay
independent. Rust 1.99.1 is now also the upstream pin. The updated dependency notices
include the Apache-2.0 LLVM-exception dependencies.

The public format-55 box reopened at 24,000 mm³ with unchanged original bytes.
A separate format-56 copy reopened at the same volume. Retain the pre-update
backup when rolling back designs saved in the new format.

The exact upstream [merge-queue CI](https://github.com/tangency-labs/solidcraft/actions/runs/43386084854)
passed Linux tests and Clippy, reference and doc tests, repository checks and Wasm
compilation. The local fork ran one grouped Cargo compilation in
716.9 seconds and 135 passing test executions
in 5.2 seconds. Native release, browser CAD and Workspace
Wasm builds took 1037,
1370 and 8
seconds respectively. MCP, Workspace, project, upload, observer, ZIP and restart
checks passed on a fresh test volume. Chromium confirmed browser CAD, offline
updates, all Workspace locales and the separate CAD window. The catalog template
and icon stayed unchanged.

Source eeecfc0a6bc692cc99bfc515131608f91391d242 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/43401620670).
The immutable tag and latest were pulled anonymously and agree on Linux amd64
digest sha256:3dd740090a58e369e56df810150755ca746ea6b065e79b95bc7fb4141ec36d38. Transfer archive target/solidcraft-unraid-upstream-7b90a309-eeecfc0a.tar
(301126656 bytes, SHA256 84ffc9097ebd507d0def36912750f6c9cb919d74a4e91dbbda4ff9dbd9d86981).

The development instance retained its volume, token and security settings and
reopened the public sample read-only. Obsolete owned build resources were retired.
Two validated archives, the rollback image and private backups remain.

## 2026-11-12 fixed 0.40.1 snapshot

Selected 9fd103a0f3d3232052c42a7e580e97c0c4686011 once, 394 commits after e8e73e11, on codex/unraid-mcp-web.
Fork main was already an ancestor. See [SolidCraft upstream](https://github.com/tangency-labs/solidcraft)
for application features and changes.

The dependency lock follows upstream and the two Unraid workspace package
versions. The Unraid toolchain keeps Rust 1.99.1, while upstream CI pins 1.98.0.
The observer copies the new cut cache independently. Linked design checks
retain project confinement before accessing paths. GLB export uses one
project-relative destination and the existing strong revision gate. The
public format-52 box reopened at 24,000 mm³ and kept its original bytes. A
separate format-55 copy reopened at the same volume. Retain the pre-update
backup for rollback when designs are saved with the new format.

The exact [upstream CI run](https://github.com/tangency-labs/solidcraft/actions/runs/43178743670)
passed repository and SolidCore checks. App native tests and Wasm compilation
were skipped in that run. Local license, layering and list checks passed.
One grouped Cargo test compilation covered 15 selections
with 371 passing test executions. Compilation took
662.4 seconds and tests took 24.5
seconds. The optimized native, CAD Wasm and Workspace Wasm builds took 844,
1,357 and 7 seconds respectively. Earlier attempts diagnosed a Rust type
change and upstream's moved icon paths. The container workflow's time budget
is 90 minutes after the previous passing job took 59 minutes and 35 seconds.
The isolated candidate
passed the MCP, Workspace, project, observer, live event, deletion, ZIP,
login, upload and restart proofs. Chromium verified the independent CAD
browser, offline updates, all Workspace locales, language persistence and
the separate CAD window. The canonical template and icon were unchanged.

Source 3c24a2a86c3863c80ae7c4f168322cdea16e0ff6 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/43190289907).
The immutable tag and latest were pulled anonymously and agree on Linux amd64
digest sha256:ca8fd0fd7bc81899a2f55cbef36db6cd108fa96b4dc4d8694dc2c06a6c218b8c. Transfer archive target/solidcraft-unraid-upstream-9fd103a0-3c24a2a8.tar
(280836096 bytes, SHA256 19e8125328fc726790e4f0b0a3e53600433c1fdeae6ab5b82583cb72454acb48).

The local test instance retained the same volume, token and security settings
and reopened the public sample read-only. Verified obsolete containers,
images and duplicate packaging outputs were retired. Two validated transfer
archives, a rollback image and private backups remain.

## 2026-11-10 fixed 0.40.0-rc.3 snapshot and localized workspace

Selected e8e73e11abec7149cf2945982553c0f9132a97ea once, 212 commits after f9ed9a90, on codex/unraid-mcp-web.
Fork main was already an ancestor. CAD development remains with
[SolidCraft upstream](https://github.com/tangency-labs/solidcraft).

The workspace header follows browser language preferences with a US English
fallback and keeps the manual language choice locally. German, US English and
Easy British English cover the live workspace, sign-in, file and session
views. The localized workspace footer uses its product name. The browser CAD
button requests its own window without an opener or a navigation in the
workspace. Browser CAD retains its separate preferences and model storage.

The observer uses the shared viewport interfaces and preserves the read-only
model boundary. The OpenGL/WebGL regression follows the viewport shader into
its new crate. MCP STEP and IGES aliases retain project-relative single-file
writes. The public format-51 model reopened with the same 24,000 mm³ volume and
unchanged source bytes. A format-52 copy reopened with the same volume. Keep the
pre-update backup when rolling back from designs saved with the new format.

The exact upstream [CI run](https://github.com/tangency-labs/solidcraft/actions/runs/42777176484)
passed its repository checks. Its native test and Wasm jobs were skipped for
that head. Local native and Wasm Clippy, licensing and repository checks passed.
One grouped Cargo compilation covered 11 selections and
302 passing test executions. The initial grouped compilation took 1,142 seconds. The cached retry and test execution took
24.2 and 19.4 seconds respectively.
Separate optimized native and Wasm builds remain necessary. The isolated
candidate passed MCP, workspace, project, observer, live events, deletion, ZIP,
login, upload and restart proofs. Chromium verified all three footer labels,
language selection by keyboard, reload persistence, incoming live content and
a separate CAD window. The canonical template and icon were unchanged.

Source dbfbfa59111f35fcb4e1b623832cfa51deff3a37 passed the [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/42796595408).
The immutable tag and latest were pulled anonymously and agree on Linux amd64
digest sha256:0b4c2fe16c3b365e0bfb997fdc70b2e5e90748c3bcb931c97bca2db0b9b7f39f. Transfer archive target/solidcraft-unraid-upstream-e8e73e11-dbfbfa59.tar
(266472960 bytes, SHA256 fa2a3b1fb7fec91417a1ce985a32a7bfbd6112dcbb4409b9633ae12b4f280831).

The local test instance was refreshed with the same volume, token and security
settings. It reopened the public sample read-only. Verified obsolete containers,
images and duplicate packaging outputs were retired. Two validated transfer
archives, a rollback image and private backups remain.

## 2026-11-09 fixed 0.40.0-rc.3 snapshot and in-tree SolidCore

Selected f9ed9a90b453517d83e787169887c180e17656fd once, 2923 commits after ae1d85e5, on
codex/unraid-mcp-web. Fork main was already an ancestor. Original CAD changes
belong to [SolidCraft upstream](https://github.com/tangency-labs/solidcraft).

The kernel sync brings the Apache-2.0 SolidCore source into the upstream
repository. Cargo uses the selected subtree for SolidCore and its record
crate. Shipped licences include the real SolidCore licence and NVIDIA notice
even when a Windows checkout represents their symbolic links as text. The
shared MCP server handles internal Workspace status and snapshot RPCs through
an application hook. These methods remain private to the worker. HTTP clients
cannot call them. The public save tool retains the overwrite option, with the
existing shared strong revision checks. The observer uses the shared PNG
base64 encoder and the independent browser copy retains its separate model.

The upstream Docker run failed at the Trunk release download. The Unraid
workflow fetches the same pinned Trunk 0.21.14 from the official release API
alongside the pinned wasm-bindgen and Binaryen archives. Docker validates all
three SHA256 values before using the binaries. The named tool context passed
an offline Docker check. The publication workflow also watches changes under
the kernel subtree.

Native all-target Clippy, Wasm compatibility and scoped Wasm Clippy, formatting,
licences, assets/icons, layers, lists, UI containers, mesh-decision and skill
checks passed. Targeted selections report 809 passing executions and
0 known upstream failures. The isolated fresh-volume candidate passed
MCP modelling, authentication, session isolation, restart persistence and the
Workspace file, project, observer, live event, deletion, ZIP, login and upload
checks. The real browser and independent copies were checked. A native format
51 public design reopened without modifying the original bytes. The SDK also
verified the private RPC boundary, per-file revisions and preserved newer data
when writing a separate copy.

Source 9e7c3f107039e0c0adc6567a761d2007334b86d7 passed the exact [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/42602121731).
The commit tag and latest were pulled anonymously and agree on source and
Linux amd64 digest sha256:a0b152997c3a09c9cc798d74b0465d9a2493b2678835bf05614c56c80dd56d9b. Transfer archive
target/solidcraft-unraid-upstream-f9ed9a90-9e7c3f10.tar (262213632 bytes, SHA256 f849f267c5d7eab055631dca85c2f72038abe5fa0f6fb80af7e71beca746fe0b).
The local test instance was refreshed with the same volume, token and security
settings, and the public example reopened without changing its bytes.
Owned obsolete build resources were retired. A rollback image, two validated
transfer archives and private backups remain. The catalog template and original
icon match their public blobs.

## 2026-11-08 fixed 0.40.0-rc.3 snapshot and SolidCore update

Selected ae1d85e5d4e32183258b3d301fb26b8687f4b969 once, 115 commits after 9325e3ac, on
codex/unraid-mcp-web. Fork main was already an ancestor. Original CAD changes
belong to [SolidCraft upstream](https://github.com/tangency-labs/solidcraft).

SolidCore and its record library use the Apache-2.0 revision
a445bdaac60a980b0e9d1dba3ee28eb7ada44f50. Rust stays on 1.99.1.
Native format 51 incorporates its previous pending changes and adds
persistent canvas locks. The browser stages kept-design recovery with
progress and cancellation. The browser-tree merge retains the fork's
render-aware rows and the new upstream feature rows under bodies. The
independent Workspace copy uses the equivalent public opening API.
The gateway confines the new sketch.replace file operand to the selected
project, including in normalized batches, and takes the shared file gate
without changing the loaded revision. DXF export remains a
revision-protected single-file write.

The first public container build hit a release-asset HTTP 504. The workflow now
fetches the same pinned wasm-bindgen and Binaryen archives through the official
GitHub API before Docker builds, and Docker verifies the SHA256 values. Only the
two public tool archives enter the separate context. The local build produced
byte-identical browser assets and the Docker context worked without network access.

Native all-target Clippy, Wasm compatibility and scoped Wasm Clippy, formatting,
licenses, assets/icons, layers, lists, UI containers, the mesh-decision ratchet
and skill checks passed. Affected selections report 932 passing executions
and 3 known upstream failures. The [upstream rc.3 packaging run](https://github.com/tangency-labs/solidcraft/actions/runs/42413691677)
also passed, including Linux x86_64 and WebAssembly. The fresh-volume candidate
passed modelling, authentication and session isolation, persistence, Workspace
files, project boundaries, live observation and events, confirmed deletion,
streamed ZIPs, remembered logins and uploads. The real browser and independent
copy were checked. An official MCP SDK reopened existing format-51 files
without changing their bytes, retained unrecognized format-52 data in a separate
copy, and verified sketch replacement, DXF revision conflicts and canvas
locking across save and reopen.

Source 05b1d958fd1c282589cca4af5b491a7fa7db88c8 passed the exact [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/42477872443).
The commit tag and latest were pulled anonymously and agree on source and
Linux amd64 digest sha256:645fabc104eba80253d797a5d32201d8ee2af2e1a9483293594cf4bd9c32b768. Transfer archive
target/solidcraft-unraid-upstream-ae1d85e5-05b1d958.tar (258800128 bytes, SHA256 dcda4728f820e7de618638e774a3605fa799f93c3474da499dd8b1cd400fb936).
The local test instance was refreshed with the same volume, token and security
settings, and the public example reopened without changing its bytes.
Owned obsolete build resources were retired. A rollback image, two validated
transfer archives and private backups remain. The catalog template and original
icon match their public blobs.

## 2026-11-07: fixed 0.40.0-rc.2 snapshot for glass and sketch division

Selected 9325e3ac8cc1dcad67bc5d218274e89e8a9b26fc once, 24 commits after dad36398, on
codex/unraid-mcp-web. Fork main was already an ancestor. Original CAD changes
belong to [SolidCraft upstream](https://github.com/tangency-labs/solidcraft).

The snapshot adds glass material settings, persistent points at fractions of a
sketch curve, and workspace-specific panel layouts. Rust 1.99.1, the locked
dependency graph, the kernel pins and the shipped license inventory are identical.
The original Linux CI for the preceding code commit reports 13494 passes and
30 known failures. The selected successor folds generated locale and feature
documentation. The HTTP integration retains its independent browser, session
observer and existing file gate. The changed render and panel commands introduce
no additional gateway filesystem outputs.

Native all-target Clippy, Wasm compatibility and scoped Wasm Clippy, formatting,
licenses, assets/icons, layers, lists, UI containers, the mesh-decision ratchet
and skill checks passed. Affected selections report 827 passing executions
and 0 known upstream failures. The fresh-volume candidate passed modelling,
MCP/authentication and session isolation, persistence, Workspace files, project
boundaries, live observation and events, confirmed deletion, streamed ZIPs,
remembered logins and uploads. The actual browser and independent copy were
checked. An official MCP SDK reopened a format-51 fixture and preserved its bytes.
The newer-design test reported unrecognized format-52 content and preserved it
in an explicitly saved copy. A saved sketch reopened with its quarter, half and
three-quarter constraints. A saved glass assignment reopened with its roughness,
dispersion and film parameters, and the solid retained its volume. Native saves
use format 51 with additional pending markers. Older builds may refuse them.

Source 77767efad13545b5fed806256e6c2ed310aef083 passed the exact [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/42359638495).
The commit tag and latest were pulled anonymously and agree on source and
Linux amd64 digest sha256:3ba7a501aaecbf1f73b7c0a8319dde099026c063d9ebebac31d0928d354d931b. Transfer archive:
target/solidcraft-unraid-upstream-9325e3ac-77767efa.tar (247202304 bytes, SHA256 5ebe636463cb51c4a1afadfe30a85e6d6d3659a3988d90d5468c2a57a80b3c09).
The local test instance was refreshed with the same volume, token and security
settings, and the known public example was reopened without changing its bytes.
Owned obsolete build resources were retired; a rollback image, two validated
transfer archives and private backups remain. The catalog template and original
icon are unchanged. No Unraid instance was installed or updated.

## 2026-11-06: fixed 0.40.0-rc.2 snapshot and newer-design handling

Selected dad363980baf5c29aaab46c879be3df64ad72281 once, 253 commits after 9e3e403b, on
codex/unraid-mcp-web. Fork main is already an ancestor. The application version
is unchanged; this is unofficial container integration, not a SolidCraft release.
Original CAD changes belong to [SolidCraft upstream](https://github.com/tangency-labs/solidcraft).

The snapshot updates egui/eframe to 0.37 and cadmpeg to 0.6.7 without floating
either SolidCore revision. The development and publication toolchain stays
Rust 1.99.1. Shipped licenses were regenerated for the complete fork graph.
The original Linux CI for the preceding code commit reports 13375 passes and
30 known failures; the selected successor folds generated locales and docs.
The integration preserves the observer and browser handoff through the updated
UI, adds the new typed texture reads to the shared file gate and retains separate
project and revision checks for outputs. The gateway accepts inline MCP batches
only; persisted scan paths cannot bypass project preflight. Native/desktop
behavior for those upstream commands remains available.

Native all-target Clippy, Wasm compatibility and scoped Wasm Clippy, formatting,
licenses, assets/icons, layers, lists, UI containers, the mesh-decision ratchet
and skill checks passed. Affected selections report 573 passing executions
and 0 known upstream failures. The fresh-volume candidate passed modelling,
MCP/authentication and session isolation, persistence, Workspace files, project
boundaries, live observation and events, confirmed deletion, streamed ZIPs,
remembered logins and uploads. The actual browser and independent copy were
checked. An official MCP SDK reopened a format-51 fixture and preserved its bytes.
The newer-design test reported unrecognized format-52 content and preserved it
in an explicitly saved copy. Native saves stay on format 51 with additional
pending markers; older builds can still reject them.

Source 4d058b475d6917e6164e62e30263c4865c9cd0e1 passed the exact [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/42195580119).
The commit tag and latest were pulled anonymously and agree on source and
Linux amd64 digest sha256:e274add246ed3b272af11b541ea0ff52060aaf17986e13da007400caebc86546. Transfer archive:
target/solidcraft-unraid-upstream-dad36398-4d058b47.tar (246297088 bytes, SHA256 7cf51202cc009e038cd790ec097ecde6634c5def16bd03b3c560e275d54e62f4).
The local test instance was refreshed with the same volume, token and security
settings, and the known public example was reopened without changing its bytes.
Owned obsolete build resources were retired; a rollback image, two validated
transfer archives and private backups remain. The catalog template and original
icon are unchanged. No Unraid instance was installed or updated.

## 2026-11-04: fixed 0.40.0-rc.2 snapshot, record types and native format 51

Selected `9e3e403b3f8624a8c312d6fd8552f10280b65514` once, 92 commits after the
published `4bdffef0` baseline. The merge stays on `codex/unraid-mcp-web` and
preserves published history and all Workspace/HTTP MCP additions. Fork main is
checked separately by ancestry. This is unofficial container integration; original
CAD features and changes belong to [SolidCraft upstream](https://github.com/tangency-labs/solidcraft).

The kernel pin remains `8ddce901671f1cebd9214a31d21895d725e886c8`. Upstream now
shares portable geometry/record types through Apache-2.0 `solidcore-record`, pinned
at `f5e8e9a29e0c9b7cf6c4040a5bc8878382b3c62f`. The exact compiler remains Rust
1.99.1, matching the successful original Linux CI. No dependency revision floats,
FFI/platform bridge or unrelated dependency upgrade is introduced. Shipped license
notices are regenerated for the complete graph including the gateway.

The new headless panel backend is combined with existing authoritative Workspace
metadata and asynchronous observation. A regression exercises layout edits, a refused
mixed atomic batch, subsequent CAD edits and independent observation telemetry.
Observer tests import the new record types directly. Two desktop-only UI imports
are conditionally compiled, fixing the stricter Wasm lint without changing behavior.
The short AGENTS router remains below its 5000-character limit and links the full
fork rules. New CLI kernel-corpus export/setup code is not exposed as an HTTP MCP
file writer; headless layout state is in memory and cannot open native windows.

All expanded relevant CI gates pass: native all-target Clippy, Wasm compatibility
and scoped Wasm lint, formatting, licenses, assets/icons, layers, sorted/pending
lists, UI containers, mesh-decision ratchet and skill checks. The whole suite
was not rerun. The affected test selections report 455 passing executions, including
MCP, persistence, gateway, old automatic-thread sizing/editing, alignment frames,
fillet response contracts and independent cold display caches. One unchanged
known upstream native-wire test fails exactly as in the original CI; assertions,
fixtures and failure inventories are unchanged. The exact original Linux job
reports 11924 pass and 31 known failures, with no unexpected regression.

The fresh-volume candidate passes authentication/session separation, modelling,
PNG/STEP, restart persistence, logs, project/revision boundaries, Workspace, observer,
live updates, deletion/streamed ZIP, remembered logins and upload tests. Official
MCP SDK 1.32.1 exercises compact/paged command discovery, in-memory panels, old-format
13/47/48/49 opening, unchanged original bytes and new format-51 copies. Swept fillets
retain their mode and volume through actual native save/reopen. The previous cylinder
piece-reference limitation remains explicit; no silent face remapping is claimed.
Retain backups: older builds cannot open the new format-51 saves.

The actual browser API and all 20 offline/update scenarios pass. Real captures verify
the joined search/status overview, compact folder actions, PNG thumbnails, upload
conflicts, storage footer and independent native/scan browser copies. Saved server
bytes and the MCP model remain unchanged. The catalog template and original icon
match the public repository's blobs; no catalog push is required.

Evidence is private under ignored `target/upstream-9e3e403b-20261104/`.
Published source `bafb0e2953d8afb3a17d69174cee37ad0a437453` is the tested merge of the previous
integration and the fixed upstream snapshot. Exact [container workflow 41807735288](https://github.com/denara/solidcraft-unraid/actions/runs/41807735288)
passes its fresh-image checks before publication. Anonymous pulls of the immutable
commit tag and `latest` agree on Linux amd64, source and digest
`sha256:ae2f5720f7be6e486514ab6ac21c9f2849b8a62411f58a5715f17c3ad3a08799`.

Transfer archive: `target/solidcraft-unraid-upstream-9e3e403b-bafb0e29.tar` (236,416,512 bytes),
tag `solvecraft-unraid:upstream-9e3e403b-bafb0e29`.
SHA256: `931791d80f83e9199ad5b496be570024bb346ee5fe66c133d7896ad2ec5284eb`.
Independent verification checks the tar/tag/source, every content blob, architecture
and absence of private token/origin environment values.

The surviving local `solvecraft-solvecraft-1` is healthy on the immutable published
image. Its data volume, existing MCP token, port/origins, environment, ownership and
resource/security limits are unchanged. A private scoped data/configuration backup
and the previous validated image remain. Authenticated SDK checks reopen the known
public design read-only at 24000 mm3 and render an unsaved test model; original bytes
remain identical. Browser-cookie Workspace login/logout, live SSE, saved properties,
client assets and independent web startup pass after replacement. No real file is
replaced by a smoke test.

Cleanup removes 11 verified own build/check/candidate containers,
the obsolete candidate/application tags and 14
verified old transfer archives. The newest two validated archives, compact records,
useful toolchains/registry/compiler caches, all data volumes, private backups and
one previous validated rollback image remain. An unverified legacy prototype archive
is preserved. No global prune, data-volume deletion or new full Docker-disk backup
is performed. Build storage remains under the unchanged 120/160 GiB monitored limits
and system/cache-drive reserves. Detailed sizes and removal manifests stay private.

The canonical Unraid XML and original icon still match their public catalog blobs;
no metadata push or submission is needed. No Unraid installation, application release,
release branch/tag, nginx or DNS change is performed. To install, save active work,
keep pre-update server/browser backups, update the existing Unraid container and
reload the browser. Older builds cannot read new format-51 saves.


## 2026-11-03: fixed 0.40.0-rc.1 snapshot and matching Rust toolchain

Selected `4bdffef06180fb3a2e8fbd4b15c7d3f60e55bd11` once, 678 commits after
validated `544de55b`. Integration remains on `codex/unraid-mcp-web`; fork main
is checked separately by ancestry. This is unofficial container integration, not an
upstream app release or an Unraid installation. Original CAD changes belong to
[the upstream project](https://github.com/tangency-labs/solidcraft).

The earlier compile failure came from building the pinned dependency with Rust 1.95.
The unchanged solidcore revision `8ddce901671f1cebd9214a31d21895d725e886c8`
builds with upstream CI's Rust 1.99.1; local and published Docker builds now use it.
The declared upstream minimum remains 1.95, but it is insufficient for that dependency
here. No dependency pin was floated: the upstream Cargo manifests/lock are merged
with the existing gateway dependencies. Solidcore is the only new external package
against the previous published graph; its Apache-2.0 license and NVIDIA/Solidcore
notices are included. Truck is removed by upstream. No native CAD/unsafe bridge is added.

The new kernel's independent observation copies isolate kernel/mesh/volume/plan,
placed/mirrored mesh, joint and iso-curve caches. Iso-curves and combs participate
in bounded metadata and visual revisions. Fallible world placement/camera/scene
calls return preview errors without invoking the renderer or changing the editor.
The new diagnostics.profile trace writer has project confinement, transfer leases
and per-file strong revision gates, including normalized batch aliases.

Relevant checks: 146 gateway tests, 285 affected kernel/document/IO/MCP/CLI tests,
four kernel isolation tests, three document display-cache tests and the engine
snapshot check pass. All 187 selected analytic rig cases pass (solids, import,
tessellation, booleans), without a known failure in those areas. Native all-target
Clippy, Wasm compatibility and scoped Wasm lint, formatting, licensing, assets/icons,
layers, lists, UI containers and skills pass. The native and both Wasm release
builds complete under the unchanged storage guards.

One selected unit test still fails exactly as in the original project:
`native::tests::box_and_fillet_have_stable_wire_records` (5 versus 3). It is already
listed unchanged in upstream's `tests/KNOWN_FAILING_TESTS`; the official Linux job
counts 11573 passing and 31 known failures. Its assertion and fixture remain intact.
The private selection runner rejects unexpected failures and unexpectedly passing
listed tests; no fixture was blessed and no test skipped.

Native format 49 is verified with public format-47/48 and legacy-13 designs,
parameters, 24000 mm3 measurement, STEP/BOM/DXF, linked-source digests, extraction,
OBJ/MTL, queued HDR rendering, scans, equations, print faces, mesh orientation and
assembly/pattern origins. Originals remain byte-identical; only new copies use 49.
The new kernel intentionally uses one closed cylinder wall where the previous
kernel listed two pieces. The old exact mesh-centroid/topology comparison is retained
as a diagnostic, not claimed as a cross-kernel guarantee. Analytic volume
`17100 + 1216*pi` is preserved, as are the other face identities. The old cylindrical
piece names are explicitly refused and require reselection; this is a compatibility
limitation, not a silent remapping. Retain backups/rollback: older builds cannot read
new format-49 saves. Existing files are not automatically migrated.

The isolated fresh-volume candidate passes modelling, PNG/STEP, authentication,
separate sessions, file/origin/project/revision protection, restart persistence,
logging, Workspace, observer, live inventory, deletion/streamed ZIP, remembered
logins and uploads. The official MCP SDK verifies the new I/O paths and migration.
Real browser assertions/screenshots cover batch upload conflicts, the unchecked
"Für alle Dateien übernehmen" choice, joined search/status layout, compact folder
actions, capacity footer and independent native/scan copies without server writes.
The actual browser API and all 20 offline/update scenarios pass.
Evidence stays private in ignored `target/upstream-4bdffef0-20261103-resume/`.

Published source `abeb4a6cc95fe023b5b4ab5d978fc5091af117c9` is a merge of the
previous integration history and the fixed upstream snapshot. The exact
[container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/41647527407)
passed all image checks and publication. Anonymous pulls of the immutable commit
tag and `latest` match source labels, Linux amd64 and digest
`sha256:e3354541c6a615bd1cec0d2eed52e913ba7f878d2fbaed59659cb387b3b79586`.

Transfer archive: `target/solidcraft-unraid-upstream-4bdffef0-abeb4a6c.tar`
(232,724,992 bytes), tag `solvecraft-unraid:upstream-4bdffef0-abeb4a6c`.
SHA256: `8fe1c0b8d57cb58542278a3e8ab5700050a4b7a9f317e333380bddf9a9b4ddc5`.
An independent pass verifies the tar, tag, source/architecture, absence of private
credential/origin environment values and all eight content-blob hashes.

After a verified private data/configuration backup, the local Compose runtime uses
the immutable new image. Health, authenticated official-SDK MCP, read-only 24000 mm3
public-design reopen, an unsaved 4000 mm3/PNG trial, cookie login, live metadata,
browser assets and logout pass. Original public file bytes, data volume, MCP token,
user, environment, ports and resource/security settings are preserved.

Only then were 20 verified own build/check/candidate containers and two obsolete
application images removed. One healthy development runtime remains. The previous
validated image and useful toolchain/registry/cache resources, all data volumes and
private backups remain. The latest two validated transfer archives are retained;
ten older archives (including nine legacy names with independently checked hashes
and manifests) were retired. One verified generated Workspace copy was removed;
two differing older binary/web copies remain as diagnostic evidence. The native
host cache is about 21.5 GiB and its disk image about 73 GiB, below the unchanged
120/160 GiB ceilings. There was no global prune or data-volume deletion.

The canonical template/icon still match `denara/unraid-templates` main
`ffa25fd39fbca2c4d5da2c868d5d0eed7b371925`; no catalog commit is needed. Unraid,
nginx and DNS were not modified. Back up server and browser designs before the
manual Unraid Docker update; reconnect MCP and reload the browser afterward.
Later upstream movement to `c553365a2197a689e749389a6fbf707a38df9b61` was observed
after validation and is deferred to the next fixed snapshot.

## 2026-11-02: fixed 0.30.0 snapshot, native format 48 and bounded build storage

Selected `544de55baaa34f44956aa4d377596929490f1dbe` once, 160 commits after
validated `7239c958`. The sole `codex/unraid-mcp-web` branch was synchronized
at `bc4770a1`; fetched fork main remains an ancestor. Four later upstream commits
observed during validation are deferred to the next fixed snapshot. For upstream
CAD functions and changes see [the original project](https://github.com/tangency-labs/solidcraft).
This is unofficial integration, not an upstream application release or Unraid installation.

All published integration features are retained: independent browser CAD and server
MCP, immutable projects, common path/revision/transfer gates, cookie-only remembered
logins, live Workspace inventory and session metadata, previews, independent browser
copies, read-only observation, confirmed deletion, bounded streaming ZIP64 with
backup exclusions, manual projects, multi-file uploads and per-batch conflict choices,
and the shared-volume capacity footer. The canonical Unraid Overview and icon are
unchanged; build-machine tooling is not an additional runtime product feature.

The gateway confines `compare_picture` and `inspect.compare_picture` image references
for direct, execute and normalized batch calls without treating geometry references
as paths. Queued render preparation/status keeps HDR sources under the shared read
gate. Typed exporter command IDs determine formats independently of suffixes.
Ordinary and typed OBJ exports preflight both OBJ and sibling MTL paths and their
independent strong revisions before either write. A stale MTL leaves both outputs
unchanged. Multi-file URDF remains blocked even with a misleading filename suffix.
These paths have gateway regressions and actual official-SDK integration checks.

Native format 48 includes the selected upstream pending fields. Public legacy13 and
format47 examples reopen with parameters, 24000 mm3 volume and source bytes preserved;
new files alone use format48. Captured cross-component face placements retain 1008 mm3,
and parameter-expression circular-pattern origins survive a native48 roundtrip.
STEP/STL/3MF, OBJ/MTL, BOM/DXF, linked-source digests, extraction/aliases, embedded HDR,
reference scans, equations and print faces pass their relevant checks. Two queued CPU
render shots remain independently accessible without dirtying saved source state.
The Git-free production cache policy still rebuilds unknown-source evaluation caches.

Relevant source checks pass: 145 gateway tests, 70 affected library selections,
94 additional new upstream regression cases, five CLI integration suites and
32 native web/helper tests. Two earlier UI corner cases passed separately and the
complete affected sketch selection passed serially; no assertion was weakened or
failing product check waived. Native all-target Clippy, 13-crate Wasm compatibility,
scoped browser/client Wasm lint, formatting, licensing, 1003 attributed assets,
363 original icon masters, layers, lists, UI containers and 17 skills pass.
The final release artifacts build successfully. Actual software-GL capture/depth
checks pass 27 tests, 22 additional UI cases pass, and the real browser API and all
20 offline/update scenarios pass.

The fresh labelled candidate passes modelling, PNG/STEP, authentication, session
isolation, project/revision/path protections, restart persistence, logging, Workspace,
observer, live inventory, deletion/ZIP, remembered-login and upload checks. Official
MCP SDK checks confirm native migration, new output paths and original-byte preservation.
Real browser screenshots and assertions cover multi-file upload conflicts, the unchecked
"Für alle Dateien übernehmen" choice, joined status/search layout, compact project actions,
capacity footer and independent format48 native/scan copies. Browser changes leave
saved server files untouched. Evidence is retained privately under ignored
`target/upstream-544de55b-20261102/`.

Local Windows Cargo/Trunk/compatibility builds now use the marked cache-only native
filesystem and `packaging/unraid/build-storage.ps1`, with private paths in ignored
`target/build-storage.json`. The monitored ceilings are 120 GiB of cache data and
160 GiB for its physical disk image, reserving 30 GiB on the system drive and 80 GiB
on the cache drive. Incremental compilation is disabled. Unit checks cover thresholds,
strict name/task/image/workspace/target/registry identity and junction exclusion.
A real controlled disposable build stops at its own 1 GiB test limit while the
existing runtime remains healthy; a successful guarded Cargo run also passes.
The runner's optional browser network peer must be an owned isolated candidate with
an owned test volume. Runtime projects, tokens and data volumes are outside cleanup.
A storage-related interrupted build was resumed after verified private recovery;
previously passed source checks were preserved rather than rerun wholesale.

Published source `a8de7a7a03aed662ab74f1f31f77f814d6a42c75` on `codex/unraid-mcp-web`.
The exact [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/41447951359)
passed before publication. Anonymous pulls of `sha-a8de7a7a03aed662ab74f1f31f77f814d6a42c75`
and `latest` resolve to the same Linux amd64 image, with source labels checked.
Published digest: `sha256:a209ba8753646e94941667a646fee1256fae702eeff834739917850d277f565e`.

The transferable archive is `target/solidcraft-unraid-upstream-544de55b-a8de7a7a.tar`
(191,694,336 bytes), tagged `solvecraft-unraid:upstream-544de55b-a8de7a7a`.
SHA256: `14a98b80e1a06bcbe19fe20c74314e1fd38023cfc1186be631f3ba5c11b5d34c`.
An independent read rechecks its checksum, tar structure, repository tag, source label,
architecture, absence of private token/origin environment values and all eight
content-blob hashes. The archive and evidence stay ignored, outside publications.

After a fresh private data/configuration backup, the local development instance was
selected by its immutable source tag in ignored configuration. Health, authenticated
MCP, 24000 mm3 public-design reopen, temporary 4000 mm3/PNG, browser cookie login,
Workspace events/metadata and web startup pass. Saved public source bytes, data
volume, token, ownership, ports and security/resource settings are preserved.
Only then were 31 verified inactive build/check/candidate containers removed.
One healthy development runtime remains; volumes, native cache, useful toolchain,
private backups and the prior image remain available. No global prune was used.

Canonical template/icon blobs still match `denara/unraid-templates` main
`ffa25fd39fbca2c4d5da2c868d5d0eed7b371925`; XML and unofficial authorship are checked.
There is no metadata change, catalog commit or new portal submission for this image.
Unraid was not modified. Before manually using its Docker update action, retain a
private backup and rollback image: older builds cannot open newly saved format48
files. Reload the browser after updating. Existing files are not automatically migrated.


## 2026-11-01: fixed upstream 0.29.0 snapshot and native format 47

Selected `7239c95858553997457d28c244f4234628b69ac6` once, 186 commits after
validated `251c20be`. The sole `codex/unraid-mcp-web` branch started clean and
synchronized at `91bd0ca6`; fork main is an ancestor. For upstream CAD functions
and changes see [the original project](https://github.com/tangency-labs/solidcraft).
This is unofficial integration, not an application release or Unraid installation.

All published HTTP MCP and independent browser/Workspace behavior is retained:
immutable projects, shared path/revision/transfer gates, remembered cookie-only
login, live inventory, thumbnails and independent browser copies, read-only
observation, confirmed deletion, bounded streaming ZIP64 and backup exclusions,
manual projects, multi-file uploads with batch conflict choices and the volume
capacity footer. Existing layouts, original assets and private configuration stay
intact. The canonical Unraid Overview and icon are unchanged.

The engine merge retains observer isolation for world/contact/display caches,
clipboards, upload capabilities and render-job hosts. Upstream's new body-name
cache starts empty in all scratch copies, and the new dirty-answer cache also starts
cold rather than retaining cached document comparisons. The existing isolation
regression primes both caches before checking observer and ordinary scratch copies.
User-named-design state, settled joints and original editing behavior are retained.
The generated notices conflict is resolved by regeneration with both fork packages.

Two small strict-lint adaptations retain finite circle-turn bounds and ribbon tool
behavior; invalid NaN turns are refused. The Wasm no-op blur call is a statement,
while native builds retain the original scope guard for the entire UI frame. No
lint suppression, alternate compositor or unsafe platform bridge is introduced.
The new `sys-locale` 0.3.2 dependency is MIT OR Apache-2.0, checked in Cargo metadata
and shipped notices. Toolchains remain Rust 1.95 and Trunk 0.21.14.

No new unrestricted output command is enabled. Sketch-to-part transfers and MCP
`check_parameters` operate on the model; the latter uses a checkpoint and does not
accept file-output paths. Existing exporter/script destination checks remain.
Linked-source digests and multi-link refresh keep root/scope/remote/device/symlink
checks and the shared HTTP/MCP source-reader gate. Native save backups now use an
atomic hard-link when supported, with the existing copy fallback; target/backup/
temporary names remain beside the checked destination and share the save gate.
ZIPs still omit backups without reading them, while delete confirmations remain
strict. UI upload formats and limits are unchanged.

Upstream's incremental browser loading and native viewport blur stay separate from
the independent Workspace handoff. Native format46 folded the earlier pending
fields; this post-release snapshot saves format47 for captured cross-component face
placements. Existing format46 attachments retain their original live placement
semantics. No existing file is migrated. The Git-free production evaluation-cache
policy is unchanged: unknown-source caches are rebuilt.

Relevant library checks passed: 143 gateway tests, 66 affected library selections
and 34 additional new upstream regression cases not already covered by those
selections. This includes observer cache isolation, dirty-state comparisons,
checkpoint restoration and the new MCP tool, native format/face anchors, geometry
and sketch projection, component transfers, hard-link/copy safe-write behavior,
GPU/curve display and changed UI/loading paths. Existing manual benchmark, measurement and evidence cases
retain their upstream ignore markers. No unfiltered repository test suite was run.

Full native all-target Clippy, 13-crate Wasm compatibility, scoped browser/client
Wasm lint, formatting, licensing, 880 attributed assets (264 render-resource
receipts), 362 original icon masters, layers, lists, containers and 17 skills pass.
Initial strict-lint and private shell-harness diagnostics are retained and fixed;
no failing product check was waived. The target-only slicer field remains a harmless
Wasm dependency warning, without suppressing browser/client lint.

CLI connection/help/render-host, run-result and script-roundtrip integrations pass,
as do all 32 native web/helper cases. Script export explicitly reports omitted
print-face assignments rather than pretending to preserve them.

A fresh labelled candidate on a new disposable volume, loopback port and disposable
credential passed real HTTP MCP modelling (24000 mm3), PNG/STEP, separate sessions,
authentication/origin/path denial, logging/privacy, project selection and restart
persistence. Shared strong revisions, Workspace/observer/live SSE, confirmed deletion,
bounded streaming ZIP with native-backup exclusions, remembered login/logout and
manual projects/uploads pass. The existing runtime was not mutated during these checks.

Real browser captures were inspected: multi-file drag/drop, fixed batch targets,
overwrite/skip/cancel/apply-all reset and stale-revision denial, live collapsed
groups, compact folder actions, joined overview, storage footer and an independent
native CAD copy remain correct. The new build loads the public native scan in real
WebGL with three points; browser-only changes leave saved server bytes unchanged.
Visible headless clouds retain explicit preview unavailability, while hiding the
scan permits CAD observation. No raw-scan upload policy was widened.

The official MCP SDK reopened public formats 13 and 46 without changing source
bytes. New format47 saves preserve parameters, 24000 mm3, split-face names/centroids,
STEP, BOM/DXF revisions, embedded HDR CPU rendering, equation curves and print faces.
The analytic four-face STL tetrahedron retains oriented triangles and 1000/6 mm3
signed volume through native save/reopen and STL export. Linked-file digests survive
source replacement and explicit refresh, retaining original assembly bytes.
All checked native archives pass CRCs and the Git-free production cache policy.

The new MCP `check_parameters` tool reports 3000 mm3 for a temporary 30 mm trial,
then restores the 20 mm/2000 mm3 model, parameter values and clean state. Unknown
parameters are refused and original saved bytes stay unchanged. A new native47
cross-component face attachment captures its authoring placement: moving its author
part 40 mm moves its badge by 40 mm without reshaping it. The saved and reopened
assembly retains the captured 4x4 matrix and analytic 1008 mm3 total volume.
Private proofs, fixtures and screenshots remain ignored under
`target/upstream-7239c958-20261101/`.

Actual software-GL capture/depth and the 22-case stand-up UI integration pass.
The browser API check now waits up to 120 frames for incremental linked-source
opening, retaining its tab/body checks and the unchanged assembly in the original
tab. The previous synchronous assumption failed before the open finished; no
application behavior or success assertion is weakened. The bounded queue, DXF,
shortcut/linked-source API behavior and all 20 offline/update cases pass after this
scoped harness correction. No application artifact changed for that test-only fix.

Retain pre-update designs and independent browser backups for rollback: saved
format47 files require a compatible reader. This task does not migrate existing
files.

Publication passed [the exact container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/41293917516) from validated
source [`662fe080`](https://github.com/denara/solidcraft-unraid/commit/662fe0806cdb70cd68d39da11748722b9daa4466). The fresh CI image passed modelling/PNG/STEP,
session separation, authentication/origin/path gates, restart persistence, browser
assets, logs/privacy, projects, Workspace/observer/live events, deletion/streamed
ZIP, remembered browser logins and uploads before registry push. Public Linux amd64
tags are `ghcr.io/denara/solidcraft-unraid:latest` and `sha-662fe0806cdb70cd68d39da11748722b9daa4466`.
Both tags pulled anonymously with an empty Docker configuration; image/source/platform
and direct anonymous registry manifest checks pass. Digest:
`sha256:4bba7d2af0a0e80ca88742592f84fe55167d2e52c15baaa38a94422a9afaa497`.

Export: `target/solidcraft-unraid-upstream-7239c958-662fe080.tar` (190,320,128 bytes), own tag
`solvecraft-unraid:upstream-7239c958-662fe080`. SHA256:
`f7a5a0ef72d93318353271d485692910d40ea70fc179821f93354b4002cfce40`.
The tar structure and complete checksum were independently verified again.

The sole remaining local test runtime `solvecraft-solvecraft-1` is healthy at
0.29.0 on this immutable image. Its private pre-swap data/configuration backup passed
gzip/tar integrity checks, and the actual prior 0.28.0 image remains for rollback.
Data volume, MCP token, entire environment, user, ports/origins and security/resource
limits were verified unchanged. The official SDK discovers 23 tools, reopens the
unchanged public 24000 mm3 file read-only and builds/renders an ephemeral 4000 mm3
model without saving. Cookie login/logout, protected properties/SSE and both web
asset sets pass. No real saved file was overwritten. After these checks 14 owned idle
build/check/candidate containers were removed using label/image/mount/activity
verification. Private diagnoses, all volumes, caches, toolchain, backup and rollback
resources remain; no global prune or unrelated resource removal was used.

After publication canonical XML/original icon still match catalog
`denara/unraid-templates` main `ffa25fd39fbca2c4d5da2c868d5d0eed7b371925`. XML parses;
profile/license remain untouched and no new catalog commit or CA submission is needed.
The final fetch observed `fbb00dc7b2e2afd67bc793c405acb86f6e65bf93` (19 later upstream commits),
deferred to the next fixed snapshot. Fork main is an ancestor; the validated baseline
stays `7239c958`.

On Unraid save active work, retain server and independent browser backups, update
the existing container with the same data/token/settings and reload the browser.
Retain pre-update files for rollback: older builds cannot open new native format47
saves. This task did not install on Unraid, change nginx/DNS, create application
releases/Git tags or migrate existing designs.

## 2026-10-31: fixed upstream 0.28.0 snapshot, linked-file digests and native format 46

Selected `251c20bef0f98ed15ee8807e4787a0c112e43e9a` once, 162 commits after
validated `6c9afc6f`. The sole `codex/unraid-mcp-web` branch started clean and
synchronized at `de5ac53b`; fork main is already an ancestor. For upstream CAD
functions/changes see [the original project](https://github.com/tangency-labs/solidcraft).
This is unofficial integration, not an application release or Unraid installation.

All published HTTP MCP and independent browser/Workspace behavior is preserved:
immutable projects, shared file/revision gates, cookie-only remembered login,
live inventory, PNG thumbnails and independent browser copies, read-only observation,
confirmed deletion, bounded streaming ZIP64 and backup exclusions, manual projects,
multi-file uploads with batch conflict choices and the storage footer. Existing
layouts, original assets, private settings and saved files are retained. The
canonical Unraid Overview/icon are unchanged and need no catalog update.

The link-list merge keeps the network root guard while retaining upstream's new
`changed` result and stored SHA-256 digests. The new digest cache rechecks remote/
device, network-root, scope, symlink and self-link restrictions before metadata or
cached results; existing tests cover a digest primed before a later scope denial.
`component.links` now shares the HTTP/MCP source-reader gate and cannot bless a
write revision. Headless clients see a changed source after reopening and explicitly
call Update Links; the desktop's auto-update remains its own preference. Observer
snapshots keep isolated caches/render hosts and omit all tool clipboards, including
foreign sketch data. Their new visibility index starts cold. The existing cloud
observer test now supplies defaults for the new properties and filters; visible
scans remain explicitly unavailable to the headless observer rather than yielding
a misleading empty image. Hidden scans still allow normal CAD previews.

Section reference UI behavior is retained when resolving the second conflict.
Two equivalent parser/dialog predicates satisfy Clippy without changing input or
selection behavior. No new unconstrained file-output command is enabled: mass and
cloud analysis return data, clipboard changes are in memory, and desktop preference/
crash files stay outside the headless adapter. Existing slicer/multi-output exclusions
remain. Source files use the common read gate, and no upload format/limit is widened.
External dependencies and toolchain requirements are unchanged (Rust 1.95/Trunk
0.21.14); notices are regenerated with both fork packages. Native format45 includes
browser groups/cloud properties and print faces; new saves use46 to retain linked
file digests. Existing files are not migrated. The Git-free production cache policy
continues to rebuild unknown-source caches; local release artifacts match it.

Relevant local checks passed: 143 gateway tests and 82 affected library selections
(including native format/browser groups, linked sources, mass/cloud analysis, sketch
clipboard, assembly visibility, UI, capture and section paths). CLI connection/help/
render-host checks and all 32 native web/helper cases pass. Full native all-target
Clippy, 13-crate Wasm compatibility, scoped browser/client Wasm lint, formatting,
licensing, 884 attributed assets, 362 original icon masters, layers, lists, containers
and skills pass. No unfiltered repository suite was run. Initial strict-lint and
private test-harness diagnostics were corrected and retained; none was waived.
The Condvar field used only by the native point-cloud worker is now native-only;
Wasm retains its existing synchronous path without a lint suppression. The target-only
slicer field remains a harmless dependency warning in the Wasm build.

A fresh labelled candidate on a new disposable volume and loopback port passed
real HTTP MCP modelling (24000 mm3), PNG/STEP, independent sessions, authentication,
origin/path denial, logging/privacy, project binding and restart persistence. Shared
strong revisions, Workspace/observer/live SSE, deletion and streamed ZIP with backup
exclusions, remembered login/logout and manual projects/uploads pass. The existing
runtime was not changed during isolated validation. Real browser captures were
inspected: multi-file drop, fixed target, overwrite/skip/cancel/apply-all reset,
stale-revision denial, live collapsed groups, compact actions, joined overview,
capacity footer and independent browser-native copies remain correct.

The official MCP SDK reopened public formats 13 and 45 without modifying original
bytes. Native format-46 saves preserve parameters, 24000 mm3, split-face names and
centroids, embedded HDR CPU rendering, equation curves and print faces. A public
analytic four-face tetrahedron imported from STL survives native save/reopen and
binary STL export with identical oriented triangles and signed volume 1000/6 mm3.
Linked-file digests survive native save/reopen; an independently changed source is
reported without replacing saved geometry until explicit Update Links. Its new
2000 mm3 geometry and refreshed digest then save under a new name, leaving the
original assembly bytes unchanged. All checked native ZIP CRCs pass, including
mesh and linked-assembly containers. The Git-free production cache policy matches.

The three-point reference scan survives format46 save/reopen, cookie upload,
inventory/details and real WebGL opening. Browser-only scan edits leave server
bytes unchanged; visible headless clouds remain explicitly unavailable rather than
rendered empty. Raw scan upload formats are not enabled. All helper fixtures,
private diagnostics and screenshots remain ignored under
`target/upstream-251c20be-20261031/`.

Actual software-GL capture/depth and the stand-up UI integration pass. Real browser
API, linked-source, DXF and bounded command-queue behavior and all 20 offline/update
cases pass. Format46 is forward-only for older readers; retain pre-update designs
and independent browser backups for rollback. Existing server files are not migrated.

Publication passed [the exact container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/41190942150) from validated
source [`912d7deb`](https://github.com/denara/solidcraft-unraid/commit/912d7debb9780af8ac2ca59c64903f716b8a5270). Its fresh CI-built image passed modelling/PNG/STEP,
session separation, authentication/origin/path gates, restart persistence, both web
asset sets, logging/privacy, projects, Workspace/observer/live, deletion/streamed ZIP,
remembered browser logins and uploads before registry push. Public Linux amd64 tags
are `ghcr.io/denara/solidcraft-unraid:latest` and `sha-912d7debb9780af8ac2ca59c64903f716b8a5270`.
Both tags pulled anonymously using an empty Docker configuration; source, platform
and direct anonymous registry manifest checks pass. Digest:
`sha256:2a50fe2b3f96bd95def5e76a867302fbb6ed1b3f10101f93a3edeb37a13ef6aa`.

Export: `target/solidcraft-unraid-upstream-251c20be-912d7deb.tar` (189,133,312 bytes), own tag
`solvecraft-unraid:upstream-251c20be-912d7deb`. SHA256:
`69737003ecbfc4dbeb3f4958ecd60ca261d14b0782a044a5ee2c082fac5f325e`.
The tar structure and complete checksum were verified independently again.

The sole remaining local test runtime `solvecraft-solvecraft-1` is healthy at
0.28.0 on this immutable public image. A private pre-swap data/configuration backup
passed gzip/tar integrity checks, and the actual previous image remains available
for rollback. Data volume, MCP token, entire environment, user, port/origin settings
and resource/security limits were verified unchanged. Authenticated official-SDK
MCP, unchanged public 24000 mm3 source reopened read-only, ephemeral 4000 mm3 model/
PNG, cookie login/logout, protected saved properties/SSE and both independent web
asset sets pass. No real saved file was overwritten. Then 14 owned idle build/check/
candidate containers were removed after label/image/mount/activity checks; private
diagnostics, all volumes, caches, toolchain, backup and rollback resources remain.
No global prune or unrelated resource removal was used.

After publication canonical XML/original icon still match catalog
`denara/unraid-templates` main `ffa25fd39fbca2c4d5da2c868d5d0eed7b371925`. XML parses,
profile and license are untouched; no new catalog commit or CA submission is needed.
The final fetch observed `a2365228abaf969de901f0c72714f136fb0fa214` (14 later upstream commits),
deferred to the next fixed snapshot. Fork main is an ancestor; the validated baseline
stays `251c20be`.

On Unraid save active work, retain server and independent browser backups, update
the existing container with the same data/token/settings and reload the browser.
Keep pre-update files for rollback: older readers cannot open new native format-46
saves. This task did not install on Unraid, change nginx/DNS, create application
releases/Git tags or migrate existing files.

## 2026-10-30: fixed upstream 0.27.1 snapshot, native format 45

Selected `6c9afc6f7e08672c802b4f3fb37a80529e86dfe2` once, 238 commits after validated
`c7a1cee3`. The sole `codex/unraid-mcp-web` branch started clean and synchronized
at `aac46c91`; fork main remains an ancestor. Upstream CAD functions and changes
belong to [the original project](https://github.com/tangency-labs/solidcraft).
This is unofficial integration, not an application release or Unraid installation.

All published integrations remain: independent browser CAD and HTTP MCP, headless
project-bound workers, shared path/revision/transfer gates, remembered cookie-only
login, live inventory, thumbnails/browser copies, read-only observation, confirmed
deletion, bounded streaming ZIP64, projects/multi-file uploads and storage footer.
Existing layouts, original icons, private settings and saved files are preserved.
The canonical Unraid product description/icon are unchanged.

Merge resolutions preserve the independent browser-import tick alongside upstream's
cross-tab preferences/font logic, construction-line dimension rules, CRLF skill
parsing and isolated observer state. The new cross-design clipboard is omitted from
observer snapshots so they cannot retain another design and its shared model caches;
ordinary scratch sessions retain cross-design paste. An existing isolation regression
covers both paths. The Zoom match guard is simplified equivalently for Clippy.

No new unconstrained output command is enabled. Print-face mesh orientation writes
through existing confined export paths; desktop/cloud slicer delivery stays blocked.
Settings-profile commands only echo data in a headless engine. Component extraction
keeps its existing exact destination/revision gate. Network CAD workers remain
explicitly headless and cannot discover/bridge to desktop apps. New native fields
cover equation curves/timeline joint folders (44) and print faces (45); saved files
from the new build require a compatible reader. No existing files are migrated.

Toolchains remain Rust 1.95 and Trunk 0.21.14. The upstream local AccessKit macOS
patch is MIT OR Apache-2.0; existing zbus/sha2 and original OFL CJK font subsets pass
licensing/asset rules. No unsafe native bridge is enabled. The production Docker
context remains Git-free: the new evaluation-cache source is unknown and existing
saved caches are rebuilt rather than trusted. Local release artifacts use the same
behavior, avoiding a dirty-worktree HEAD cache stamp. The target-only Slicer result
field remains an upstream harmless Wasm dependency warning; scoped browser/client
Clippy and native all-target lint pass.

Relevant local checks passed: 143 gateway tests, 69 affected library selections,
full native all-target Clippy, 13-crate Wasm compatibility, browser/client lint,
formatting, licensing, 883 attributed assets, 362 original icon masters, layers,
lists, containers and skills. The hostile-parameter test passed, as did affected
CLI integrations, all seven cache roundtrip cases, 32 native web/helper cases and
the new analytic prism common-height test. No unfiltered repository suite was run.
Actual software-GL capture/depth, stand-up UI, real browser API/linked-source/DXF/
queue behavior and all 20 offline/update cases pass. Initial lint and private
harness diagnostics are retained; no failing product test was waived.

A fresh labelled candidate, disposable volume, loopback port and test credential
passed real HTTP MCP modelling (24000 mm3), PNG/STEP, independent sessions, auth/
origin/path denial, logging/privacy, project binding, restart persistence, strong
revisions, Workspace/observer/live SSE, deletion/streamed ZIP and backup exclusions,
remembered login/logout and UI uploads. Real browser captures were inspected:
multi-file drop, fixed targets, overwrite/skip/cancel/apply-all reset, stale revision
denial, live collapsed groups, compact actions, joined overview, capacity footer
and an independent native browser copy remain correct. The existing runtime was
not mutated during candidate testing.

The official MCP SDK reopened public original formats 13 and 43 without changing
source bytes; new native format-45 saves preserve parameters, 24000 mm3, split-face
names/centroids, STEP, embedded HDR CPU rendering and file/session/revision gates.
The new equation curve and print face survive native roundtrip; the prism's height
and cone's analytic volume pass their tolerances. New native archives pass CRCs.
The three-point scan survives native45 save/reopen, cookie upload, saved metadata
and independent WebGL opening. Browser-only scan edits leave server bytes unchanged;
headless observation still explicitly refuses visible scans. Raw browser upload
formats/limits are unchanged. Evidence is private under ignored
`target/upstream-6c9afc6f-20261030/`.

Publication passed [the exact container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/41089912629) from validated
source [`c38faa72`](https://github.com/denara/solidcraft-unraid/commit/c38faa72760ca8013f2214561e713e00b1e5072a). Its fresh CI image passed modelling/PNG/STEP,
session separation, authentication/origin/path gates, restart persistence, browser
assets, logs/privacy, projects, Workspace/observer/live events, deletion/streaming
ZIP, remembered logins and uploads before registry push. Public Linux amd64 tags
are `ghcr.io/denara/solidcraft-unraid:latest` and
`sha-c38faa72760ca8013f2214561e713e00b1e5072a`. Both tags pulled anonymously using an empty Docker
configuration; source, architecture and direct anonymous registry digest checks pass.
Digest: `sha256:9a605eb2934406b65c98ea61bbef9bd59fda4e1da2d0e71e4c42ca2591fbaec0`.

Export: `target/solidcraft-unraid-upstream-6c9afc6f-c38faa72.tar` (187,040,768 bytes), own tag
`solvecraft-unraid:upstream-6c9afc6f-c38faa72`. SHA256:
`56246c805b657195d6cd68a8c359d9956a356b5c9f37ecef7919a8afccddc6eb`. The tar structure and full checksum were verified again independently.

The sole remaining local test runtime `solvecraft-solvecraft-1` is healthy at
0.27.1 on the immutable public image. A private pre-swap data/config backup passed
gzip/tar checks, and the previous actual image remains for rollback. The same data
volume, token, complete environment, user, port/origin settings and resource/security
limits were verified unchanged. Authenticated official-SDK MCP, unchanged public
24000 mm3 source reopened read-only, ephemeral 4000 mm3 modelling/PNG, cookie login/
logout, protected saved properties/SSE and both independent web asset sets passed.
No real saved file was overwritten. Then 10 owned idle build/check/candidate containers
were removed after label/image/mount/activity checks; diagnoses remain private.
All volumes, caches, toolchain, private backup and rollback resources are preserved.
No global prune or unrelated resource removal was used.

After publication canonical XML/original icon still match catalog
`denara/unraid-templates` main `ffa25fd39fbca2c4d5da2c868d5d0eed7b371925`; profile and license were
untouched, so no catalog commit or CA submission was needed. The final fetch found
`f913a2a45935722720f7cf541b9010e908ab73a7` (24 later upstream commits), deferred to the next
fixed snapshot. Fork main is an ancestor; the validated baseline stays `6c9afc6f`.

On Unraid save active work, retain server and independent browser backups, update
the existing container with the same data/token/settings and reload the browser.
Keep pre-update files for rollback: older readers cannot open new native format-45
saves. This task did not install on Unraid, change nginx/DNS, create application
releases/Git tags or migrate existing files.

## 2026-10-29: fixed upstream 0.26.0 snapshot and native format 43

Selected `c7a1cee357359145fb6ad6a8a0a5b2764e34c42e` once, 290 commits after
validated `ae07e36a`. The sole `codex/unraid-mcp-web` branch started clean and
synchronized at `1bdb06d4`; fetched fork main is already an ancestor. For upstream
CAD features/changes see [the original project](https://github.com/tangency-labs/solidcraft).
This is unofficial integration, not an application release or an Unraid installation.

All published integration behavior remains: independent browser CAD and HTTP MCP,
quiet/headless workers, immutable project binding, strong file revisions, shared
file/transfer gates, cookie-only remembered browser login, live Workspace inventory,
PNG thumbnails and independent browser copies, read-only observation, confirmed
deletion, bounded streaming ZIP64, manual projects, multi-file uploads with batch
choices and the shared-volume storage footer. Existing layouts, original assets,
private settings and saved designs are preserved. Canonical Unraid XML/icon bytes
are unchanged, so no new catalog commit is expected.

The merge preserves VFS/link confinement and isolated observer caches. The new
appearance clipboard is copied only by ordinary scratch sessions, never by an
observer. New point-cloud source reads use the shared HTTP/MCP gate. PLY/XYZ/PTS
opening is a new unsaved design, protecting its original source from implicit
native saving; scan-only designs now count as nonempty session drafts. The portable
CPU/headless renderer lacks a point-cloud pass: observation refuses a misleading
empty/partial image before snapshot work; hiding the reference permits normal CAD
observation. Import/edit/save work continues. The browser uses its separate WebGL
point pass. Browser upload types and resource limits are deliberately unchanged;
native `.sc` containers with embedded scans pass the existing bounded data policy.

Save-tool batch normalization now retains the explicit `overwrite` argument, matching
the direct tool and existing documented contract. It still requires each current
strong file revision and never overrides stale revisions or active file/transfer
locks. A real SDK test changes the file externally, rejects a stale revision even
with overwrite, then accepts the current revision and preserves the intended model.
No new unconfined output command was enabled: reference import only reads, drawing
container helpers remain library APIs, render copy is retained-image metadata in
headless mode, and 3MF component parts stay inside the single archive output. Desktop/
cloud slicer and unsupported multi-file output restrictions remain in place.

The toolchain stays Rust 1.95/Trunk 0.21.14. Upstream's Apache-2.0 winit patch supplies
Wayland gestures and the existing permissive font parser enables variable fonts;
updated dependencies/notices pass the shipped-license policy. Three equivalent
Clippy simplifications cover the HLR face predicate, sketch-extension match guard
and tree-icon condition; browser reveal uses the new upstream row identity. Initial
lint diagnostics remain private; no behavior was altered to silence a test.

Scoped checks passed: 143 gateway cases, 58 affected library selections (2,181 test
executions), affected CLI integrations and 30 native web/helper cases. Full native
all-target Clippy, 13-crate Wasm compatibility, browser/client lint, formatting,
licenses, 867 attributed assets, 350 original icon masters, layers, lists, shared
containers and skills pass. The unfiltered repository test suite was not rerun.
Actual software-GL capture/depth and stand-up UI cases, browser API/linked-source/
DXF/queue checks and all 20 offline/update cases pass.

A new labelled candidate, fresh disposable volume, loopback port and test token
passed HTTP MCP modelling at 24000 mm3, PNG/STEP, session separation, auth/origin/
path denial, logging/privacy, restart persistence, project binding, Workspace file
revisions, live observation/SSE, confirmed deletion/streaming ZIP, remembered login/
revocation and upload tests. Real browser proofs and inspected screenshots cover
multi-file drop, immutable targets, overwrite/skip/cancel/apply-all reset, stale
revision denial, live folder choices, compact actions/combined overview, footer and
independent native-design handoff. No existing runtime was changed during these tests.

The official MCP SDK reopens original public native formats 13 and 41 without changing
source bytes. Native format-43 saves preserve parameters, 24000 mm3, split-face names/
centroids, STEP, embedded HDR CPU rendering, source/output confinement and revisions.
A three-point public XYZ scan opens as an unsaved draft, survives native roundtrip,
refuses escape paths and implicit source saving, uploads as native `.sc`, and opens
independently in the real WebGL browser. Local color/point-size edits leave the server
bytes unchanged. All native ZIP CRCs pass; the cone keeps 314.1019886 mm3 within the
upstream 0.2% numerical tolerance. Evidence remains under ignored
`target/upstream-c7a1cee3-20261029/`.

Publication verified: source [`4c7db958`](https://github.com/denara/solidcraft-unraid/commit/4c7db9580faf5ee16e20ff09efe6978e8e5db151) passed [the exact container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/40846614284).
That clean CI image passed modelling/PNG/STEP, session separation, authentication,
origin/path checks, restart persistence, logging/privacy, projects, Workspace,
observer/live events, deletion/streaming ZIP, remembered login and uploads before
registry push. Both `latest` and immutable `sha-4c7db9580faf5ee16e20ff09efe6978e8e5db151` pulled anonymously;
source, Linux amd64 and direct anonymous registry manifest/digest checks passed.
Public digest: `sha256:fbc8e1d00e1680a53f9bf81362342401408b1daeb0791a2735090a065c716a86`.

Export: `target/solidcraft-unraid-upstream-c7a1cee3-4c7db958.tar` (183,386,624 bytes), own tag `solvecraft-unraid:upstream-c7a1cee3-4c7db958`.
SHA256: `329db2b310017842591a01dff1477b4ff58832ee55c5512e48561ec78db37d90`. Tar structure and the full checksum were verified again
before this record.

The sole remaining local development runtime `solvecraft-solvecraft-1` is healthy at
0.26.0 on that immutable public image. A private pre-swap data/config backup passed
gzip/tar integrity and the actual prior image is retained for rollback. The same data
volume, token, full environment, user, ports/origins and resource/security limits were
verified unchanged. Post-swap authenticated official-SDK MCP, unchanged public
24000 mm3 source reopened read-only, ephemeral modelling/PNG, browser cookie login/
logout, protected saved properties/SSE and both independent web asset sets passed.
No real saved design was overwritten. Then 9 owned unused build/check/candidate
containers were removed after label/image/mount/activity checks, with diagnoses
preserved. Volumes, build caches, toolchain, private backup and rollback resources
remain. No global prune or unrelated resource deletion was used.

After publication the canonical XML and original icon still match public catalog
`denara/unraid-templates` main `ffa25fd39fbca2c4d5da2c868d5d0eed7b371925`. Profile and license
were untouched; no catalog commit or CA submission is needed. The final fetch found
`7341b8f6be35a69c42136e58d71fe88655340d67` (12 later upstream commits), reserved for
the next fixed snapshot; the tested baseline stays `c7a1cee3`. Fork main is an ancestor.

On Unraid, save active work, retain pre-update server and independent browser backups,
update the existing container while preserving data/token/settings, then reload the
browser. Older builds cannot read new native format-43 saves. This task did not
install on Unraid, alter nginx/DNS, create application releases/Git tags or migrate
existing files.

## 2026-10-28: fixed upstream 0.25.1 snapshot, native .sc compatibility

Selected `ae07e36a7d09c6095f4de1bc7ab51067e2418093` once, 131 commits after
validated `514b0c84`. The sole `codex/unraid-mcp-web` branch started clean and
synchronized at `113c4057`; fetched fork main remains an ancestor. Upstream CAD
features/changes belong to [the original project](https://github.com/tangency-labs/solidcraft).
This remains unofficial integration, without an application release or Unraid install.

The update preserves every published HTTP MCP, independent browser CAD and Workspace
extension: mandatory immutable real projects, strong revisions/shared gates, remembered
cookie-only login, server-push inventory, PNG thumbnails, independent browser copies,
read-only observation, confirmed deletion, bounded streaming ZIP64, manual projects,
multi-file uploads, batch conflict choices and the shared-volume capacity footer.
The permanent Unraid Overview is unchanged. The upstream app-ID icon rename preserves
its original bytes; catalog synchronization is only needed if actual metadata differs.

Upstream now uses `.sc` for new native designs. The integration recognizes `.sc`,
`.solidcraft` and `.solvecraft` equally for inventory, grouping, details, bounded data-only
uploads, strong revisions and cookie-bound one-use browser handoff. New browser copies
use `.sc`; existing files retain their original names, without a bulk migration. The
persistent HTTP upload-to-MCP continuation regression uses `.sc` while preserving a
legacy-extension source. Renamed public upstream fixtures are referenced at their new
paths. New saves use format 41, including pending cylinder-reference edges; older
builds cannot read them, so retain pre-update server and independent browser backups.

Merge resolutions preserve quiet/headless MCP, the save-overwrite revision contract,
unsafe native-bridge omissions and isolated observer caches. The new placement index
cache starts independently in scratch snapshots. Upstream Update Links now memoizes
reads; every actual read still passes the network link root/device/scope/symlink guard
before cache lookup or file access, including links embedded in uploaded designs.
Review found no new file-output command requiring an added gateway exception. Async
UI-save adoption does not change the CLI's synchronous, gated writes. One upstream
boolean was simplified equivalently for the pinned Clippy version; no modelling
behavior was changed. Shipped notices were regenerated with both fork packages.

Local verification passed 143 gateway tests, 48 relevant library selections (2,154 test
executions), affected CLI cases and 29 native browser/helper cases. Native all-target
Clippy, 13-crate Wasm compatibility and browser/client lint, fmt, license, 858 attributed
assets, original icons, layers, sorted catalogs, containers and skills checks passed.
`cargo xtask ci` completed its static/native gates; its unfiltered whole-workspace test
build was deliberately stopped before execution to honor the requested scoped testing.
The separate affected suites and native/Wasm gates passed; no failing behavior test was
waived. Software-GL capture and all 11 depth cases, 12 stand-up UI cases, actual browser
API/linked-source/DXF/queue checks and all 20 offline/update cases passed.

A fresh labelled candidate with a disposable volume, loopback port and test credential
passed modelling at 24000 mm3, PNG/STEP, session separation, path/origin/authentication,
logging/privacy, restart persistence, projects, Workspace revisions, live observation,
SSE, deletion/streaming ZIP, remembered login/revocation and browser uploads. Actual
browser tests and inspected screenshots confirm multiple drops, fixed targets,
overwrite/skip/cancel and apply-all reset, stale-revision denial, live folder state,
combined overview, footer and opening `.sc` as an independent browser copy.

The official MCP SDK reopened public native formats 13 and 40 without changing source
bytes. Format-41 `.sc` saves preserve parameters, 24000 mm3, split-face names/centroids
and STEP export; native ZIP CRCs pass. Existing aliases, extract/output confinement,
strong revisions, embedded HDR CPU rendering and session isolation also pass. The
closed cone retains 314.1019886 mm3 on roundtrip, within upstream's 0.2% analytic tolerance.
Evidence and screenshots remain privately under `target/upstream-ae07e36a-20261028/`.

Publication verified: source [`f7a02d45`](https://github.com/denara/solidcraft-unraid/commit/f7a02d45d67a96e81ccee0fea437afbe590fc49f) passed [the exact container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/40662555859).
That clean CI build passed all container MCP, modelling, authentication, path/origin,
persistence, Workspace, observer, streaming ZIP, login and upload checks before push.
Both `latest` and immutable `sha-f7a02d45d67a96e81ccee0fea437afbe590fc49f` pulled anonymously, with source,
Linux amd64 and direct anonymous registry-manifest verification. Public digest:
`sha256:9d50dcf0c03c6b257b5aaa9d13dce25b5a2c08297972aa6d70dbaa48f0d4c39b`.

Export: `target/solidcraft-unraid-upstream-ae07e36a-f7a02d45.tar` (178,808,832 bytes), own tag `solvecraft-unraid:upstream-ae07e36a-f7a02d45`.
SHA256: `3c2a9fa855473edfdc8a76c6ac0473f63865dc66c9100a0b5a8ee23968a82188`. The tar structure and full checksum were checked again
before this record.

The sole remaining local development runtime `solvecraft-solvecraft-1` is healthy at
0.25.1 on that immutable public image. Private data/config backups passed gzip/tar
integrity and the actual previous image remains available for rollback. The data
volume, MCP token, user, full environment, ports/origins and security/resource limits
are unchanged. Authenticated official-SDK MCP, an unchanged public 24000 mm3 fixture
opened read-only, ephemeral modelling/PNG, browser cookie login/logout, protected
saved properties/SSE and both web asset sets passed after replacement. No real saved
file was overwritten. Only then were 9 owned unused build/check/candidate containers
removed after label/image/mount/activity checks. Diagnostics, proof/data volumes,
private backups, toolchain/cache volumes and the rollback image remain; no global
prune or unrelated resource removal was used.

After image publication, the canonical XML and original icon still match public
`denara/unraid-templates` main `ffa25fd39fbca2c4d5da2c868d5d0eed7b371925`. Profile and license
were untouched; no new catalog commit or CA submission was needed. The final fetch
still found upstream at the selected `ae07e36a`; fork main is an ancestor, with no
additional source changes to integrate.

To install on Unraid, save active work and keep pre-update server/browser backups,
update the existing container while preserving its data/token/settings, then reload
the browser. New native format-41 saves cannot be opened by older builds. This task
did not install anything on Unraid, change nginx/DNS, create an application release
or Git tag, or move existing designs.

## 2026-10-27: fixed upstream 0.24.0 snapshot, format 40 and preserved integration

Selected `514b0c84f9eb7655e3cdc986f0d44d4cd3416f4c` once, 185 commits after
validated `f006eefd`. The sole branch `codex/unraid-mcp-web` started clean and
synchronized at `dbe75ddb`; fetched fork main remains an ancestor. For SolidCraft
features/changes refer to [the original project](https://github.com/tangency-labs/solidcraft).
This is unofficial container integration, not an application release or Unraid install.

All published integration features remain: independent browser CAD and HTTP MCP,
headless/quiet workers, immutable real-project binding, revisions and file gates,
cookie-only Workspace/remembered logins, live inventory and read-only model observation,
thumbnails/browser copies, deletion, bounded ZIP64 streaming, manual projects,
multi-file drag/drop uploads with batch conflict choices and the storage footer.
The canonical Unraid Overview and original icon are unchanged; no catalog commit is needed.

Merge adjustments preserve the fork's unsafe native-bridge omissions (including the
new upstream macOS signal handler), VFS/link confinement and isolated observer caches.
New lazy measurement/surface caches and the EasyPrint host are not shared with an
observer; ordinary scratch computations retain their upstream hosts/renames. Desktop
or cloud slicer delivery is refused by gateway preflight before derived writes or
program launch; project mesh export still works. Link paths pass the upstream
remote/device/scope policy before root canonicalisation, then the existing no-symlink
confinement. Smoke tests require either explicit confinement or scope-denial diagnostics
and no credential disclosure. Upstream's new short AGENTS router is retained, with
all prior mandatory fork rules preserved in `docs/unraid-agent-rules.md`. Skill/front
matter and source-inspection checks handle a Windows CRLF checkout. The generated
shipped licenses were regenerated, retaining gateway coverage.

Local proofs use a new labelled candidate, fresh disposable volume, loopback port,
disposable credential and original/public analytic examples. The complete container
smoke/restart, project, Workspace, logging/privacy, observer, live, deletion/streaming
ZIP, remembered-login and upload tests pass. Real browser tests cover multi-file drop,
fixed targets, overwrite/skip/cancel and apply-all reset, stale revisions, live folder
state, joined layout, footer and independent native-design handoff. Actual screenshots
were inspected. Software-GL capture/stand-up integration and browser API/offline/update
checks pass, including the serialized asynchronous DXF download.

Native formats 13 and 38 open without changing source bytes; format-40 saves preserve
parameters, 24000 mm3 volume, named split faces and STEP export. A real MCP SDK client
also checks aliases, source/extract/output confinement, strong revisions, embedded HDR
native roundtrip, session separation and CPU rendering. A new closed cone roundtrip
measures 314.1019886 mm3 against analytic 100*pi (relative error 0.0182%, within the
upstream 0.2% numerical tolerance); saved/reopened measurement is unchanged. Native
container CRCs pass. Snapshot format 40 includes upstream pending cone and feature-id
references beyond the folded 0.24.0 release format; older builds cannot read new saves.

Relevant doc/IO/engine/MCP/UI/render/GPU/sketch and CLI regressions, 142 gateway tests,
native all-target Clippy, 13-crate Wasm compatibility and browser/client lint checks,
fmt, licenses/assets/icons/layers/lists/containers/skills gates are used. There is no
blanket rerun of the whole repository suite. The unchanged whole-registry hostile scan
was stopped as broader than needed; command-specific bounds and gateway protections
remain covered. Early source-inspection false positives caused by CRLF and the changed
permission diagnostic were corrected; no failing behavior test was waived.

Publication verified: [89497cd6](https://github.com/denara/solidcraft-unraid/commit/89497cd6ce04a17e295043102a956eeee695e68c)
passed [the exact container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/40480408495). The immutable tag
`ghcr.io/denara/solidcraft-unraid:sha-89497cd6ce04a17e295043102a956eeee695e68c` and `latest` were pulled anonymously, with source/architecture
and direct anonymous registry-manifest verification. Public digest:
`sha256:99886289475d22cfe27235a07a466294155e1202b8aaebeb31dee602e449401d`.

Export: `target/solidcraft-unraid-upstream-514b0c84-89497cd6.tar` (176830464 bytes), own image tag `solvecraft-unraid:upstream-514b0c84-89497cd6`;
SHA256 `90ea90d21d66ec5bd5b7c8262e64e08b49bb9dd9c95b266c88a3a2ba54909f07`. The archive was checked again before this record.

The idle local development runtime `solvecraft-solvecraft-1` now uses the verified public
image and is healthy at the existing loopback endpoint. Its data volume, MCP token,
user, ports, origins, full environment and security/resource limits are unchanged.
A private pre-swap backup passed gzip/tar integrity and the actual previous image is
retained for rollback. Post-swap checks passed authenticated SDK MCP, an unchanged
public 24000 mm3 fixture opened read-only, ephemeral modelling/PNG, browser cookie
login, protected metadata/SSE and both browser asset sets. No saved design was overwritten.
Only then were 10 owned unused build/check/candidate containers removed,
after label/image/mount/activity checks; diagnostics, both proof volumes, real data,
private backup, toolchain/cache volumes and rollback image remain. One local runtime remains.

The final fetch found `9cba66c14d38d17504d0c3efb9e04194435743b7` (5 later commits),
reserved for the next fixed snapshot. Fork main still adds no new changes. No catalog
metadata was changed. Unraid installation remains the owner's manual container-update step.


## 2026-10-26: upstream 0.23.0, manual projects and bounded browser uploads

Selected one fixed upstream snapshot, `f006eefd6e2987ec14c8ab596ad39fe11e53be41`,
127 commits after validated `ac53fc1e`. The sole integration branch
`codex/unraid-mcp-web` started synchronized and clean at `13a16c09`; fetched fork
main remains an ancestor. For SolidCraft features and upstream changes refer to
[the original project](https://github.com/tangency-labs/solidcraft). This is an
unofficial container integration update, not an upstream release or Unraid install.

The merge preserves the HTTP gateway, independent browser CAD, quiet headless
workers, project binding, cookie/Bearer separation, remembered logins, file revisions,
server-push inventory, PNG thumbnails, independent browser copies, read-only live
observation, deletion, bounded ZIP64 streaming and all published layouts. Keep the
fork's native unsafe-bridge omissions. Linked-file metadata uses browser VFS while
retaining network confinement. Observer snapshots keep isolated caches and never inherit
render-job hosts; the new component-color choice is copied without sharing mutable state.
New DXF/SVG opening is treated as an unsaved drawing, never an implicit native save
over the source. The upstream disk-change override is carried through direct and
batched `save` aliases while shared strong revision preconditions remain authoritative.
Two equivalent upstream UI expressions were adjusted for the pinned Clippy version.

Own additional functionality:

- Explicit manual creation of real projects, including visible empty folders discoverable
  through MCP, using the existing project naming and identity rules.
- Multi-file picker and drag/drop into an explicitly selected real project/subfolder;
  fixed batch targets, progress/results and cancellation. Virtual groups are not targets.
- Overwrite, skip and cancel decisions for existing names, including identical bytes.
  **Für alle Dateien übernehmen** is off by default and applies only to remaining
  conflicts in that batch/target. Every file retains its own captured strong revision;
  changed or active/leased files are never covered by blanket consent.
- Validated native/design JSON, STEP/IGES, STL/3MF, self-contained OBJ/glTF/GLB,
  textual DXF/passive SVG and PNG/JPEG templates. External glTF/OBJ companions,
  programs/scripts/HTML and generic archives are rejected. Upload does not execute CAD.
- Bounded private streaming/staging, atomic publication, owner-bound expiring tickets,
  shared HTTP/MCP/ZIP/delete gates and cleanup on abort or failure.
- Small authenticated footer capacity indicator for the actual shared-data filesystem,
  safe Rust statistics, MiB/GiB/TiB, 15-second cache and explicit unavailable state.

Limits and format decisions are documented in `docs/unraid.md`. Actual enabled
importers were exercised with original analytic/public-safe data: fourteen native,
exchange, drawing and image examples uploaded and then opened/imported through a
real MCP SDK client. PNG and JPEG became reference canvases. Embedded glTF/GLB
worked without companion fetches. The real browser created a project, dropped multiple
files, handled a single prompt for multiple overwrites, skip-all, fresh-batch reset,
explicit cancel, a concurrent revision change, invalid content and a forced selection
change. Live folder state and the joined search/status surface survived. Its uploaded
24000 mm3 design was discovered and analysed by MCP, continued under a new filename
(24024 mm3), and the source bytes remained unchanged. Actual screenshots were viewed;
this caught and corrected the idle cancel button's CSS visibility.

Validation includes targeted upstream kernel/sketch/doc/IO/engine/UI/render/MCP tests,
CLI setup/quiet/headless tests, gateway/upload/auth/path/lease/abort regressions,
Clippy for all native workspace targets and the Wasm client, 13-crate Wasm compatibility,
licenses/assets/icons/layers/lists/UI containers, software-GL capture and stand-up
integration tests, actual browser API and offline/update behavior. The browser API
harness now finishes its asynchronous UI DXF download before replacing that document
through unrelated API commands; both export and linked-design checks still run.
No blanket rerun of the whole repository test suite was performed.

The isolated labelled candidate used a fresh disposable volume. Existing smoke,
project, Workspace, live, observer, log/privacy, deletion/ZIP and remembered-login/
restart scripts passed. `workspace-upload-test.ps1` is included before public registry
publication. The final CSS-only candidate also passed persisted reopen, upload/MCP
continuation and real browser regression checks. A separate hard-limited 32 MiB tmpfs
proved the footer reads the data filesystem, updates after upload/deletion and reports
ENOSPC without altering existing bytes or exposing a partial upload; only its private
ownership marker remained after cleanup. Unavailable capacity is covered separately.
No host filesystem was filled and no real user file was deleted or overwritten.

Native format36 and legacy format13 sources reopened without changing their bytes;
measurements (24000 mm3), parameters, split-face names/centroids and STEP output were
preserved. New native and embedded-HDR round trips use format38 with verified ZIP CRCs.
Keep pre-update server and separate browser-design backups for rollback.

Local proof scripts, images and detailed evidence remain in ignored
`target/upstream-f006eefd-20261026/`. The canonical Unraid Overview lists only our
permanent additions and retains upstream authorship, the original icon and the
unofficial integration notice. Publication digest/archive, local runtime replacement
and catalog synchronization are recorded below.

### Publication and final verification

The exact source merge `92a1ea576e62f6501dcd9c6e012dc51f21423bfd` passed
[SolidCraft Unraid container run 40315015413](https://github.com/denara/solidcraft-unraid/actions/runs/40315015413).
The fresh public image passed modelling, session separation, file/origin/revision
security, logging, persisted reopen, Workspace/live/observer, deletion/ZIP, the new
manual-project/upload/MCP-continuation test and remembered-login restart checks
before registry push. Public Linux amd64 tags are `ghcr.io/denara/solidcraft-unraid:latest`
and `sha-92a1ea576e62f6501dcd9c6e012dc51f21423bfd`. Digest:
`sha256:32cd578658ea3b38dbfa2b3ee2278dd0cde64c8e9653bd3475e38ca7cad301ab`. Both tags pulled anonymously with an empty Docker configuration;
the anonymous registry manifest and source labels matched.

Archive: `target/solidcraft-unraid-upstream-f006eefd-92a1ea57.tar` (175120384 bytes), tagged
`solvecraft-unraid:upstream-f006eefd-92a1ea57`. SHA256:
`c6baa3cd04469ba9ea6d5469e92ef47a78a72b2c8e232c919e298702b2c8eca7`.

The existing local development/test runtime is healthy at 0.23.0 on that immutable
public source image. Fresh private data/configuration backups passed gzip/tar
integrity verification; the actual previous image is retained as
`solvecraft-unraid:rollback-before-upstream-f006eefd-20261026`. Data volume, MCP token,
complete environment, user, port/origin settings and security/resource limits remain
unchanged. Only the ignored image selector was advanced. Authenticated SDK discovery,
modelling/PNG, read-only reopen/measurement of the known public 24000 mm3 source,
unchanged source bytes, browser-cookie login/logout, properties, SSE and web/client
assets passed after replacement. No real design was overwritten. No rollback was needed.

After those checks, 20 owned idle build/check/browser/candidate containers were removed,
with label/image/mount/activity verification and diagnostics retained under the ignored
task directory. The auxiliary capacity filesystem was explicitly verified as its own
32 MiB tmpfs, not a named user-data volume. One healthy local test runtime remains.
No volumes, unrelated resources, reusable toolchain/build images, caches, private
backups or rollback image were removed; no global prune was used.

The canonical template was synchronized after image publication to catalog main
`ffa25fd39fbca2c4d5da2c868d5d0eed7b371925`. Only `templates/solidcraft.xml` changed, listing our permanent
project/upload/capacity additions. XML/privacy checks passed. The original icon
(blob `1a61ebc1aee9454338e8cab216f0af7a9fb269fc`), profile, license and provenance stayed unchanged.
No new portal submission or policy acceptance was performed. Repository metadata
publication is separate from the catalog's own refresh or moderation.

The final upstream fetch observed `8108646e2c0393d5eb27019f455c8231f3498579`, 17 commits after
the selected snapshot. Those changes remain for the next fixed-snapshot update;
today's validated baseline stays `f006eefd`. To install this image on Unraid, save
active work, retain pre-update server and separate browser-design backups, update
the existing container with its data/token/settings preserved, and reload the browser.
Older builds cannot read newly saved format38 designs. No Unraid installation,
nginx/DNS change, application release, release branch or Git release tag was made.
The one-off project/upload/footer request is complete; subsequent updates preserve it.

## 2026-10-25: upstream 0.22.0 with scoped renderer sources and preserved integrations

Selected exactly one upstream snapshot, `ac53fc1e6fab85a50bdc410178cc75133183393f`,
178 commits after validated `807e367b`. The sole branch `codex/unraid-mcp-web`
began clean and synchronized at `7fd57ad0`; fetched fork main is still an ancestor.
For upstream CAD features and changes see the
[original project](https://github.com/tangency-labs/solidcraft). This integration
does not create an application release or install anything on Unraid.

Merge resolutions preserve the gateway, independent browser copies, native CLI
quiet mode and all Workspace, project, login, deletion, ZIP and observer behavior.
The fork's unsafe native-platform bridge omissions remain. Linked-component paths
retain confinement while adopting upstream's new face/joint handling. Observer
snapshots retain cold contact/display caches and never inherit the new render-job
hosts; ordinary scratch sessions keep upstream render-job sharing. Immutable
settled-joint state can be shared without sharing mutable observer work.

Nested HDR/texture file sources in rendering arguments now resolve relative to
the selected project with bounded recursion, traversal/hidden/symlink rejection
and closed built-in resource identifiers. HDR inspection, settings capture,
preflight and job preparation use the shared HTTP/MCP read gate. New render PNG/
EXR destinations retain the existing strong overwrite-revision gate; existing
multi-file output restrictions remain. New and changed command output sets were
reviewed. Four narrow upstream compatibility corrections retain behavior: reuse
the existing finite-radiance predicate, simplify equivalent HDR/arc input checks,
and compile the Unix-only CLI-link helper only on Unix. Existing boundary
regressions pass: 16 deterministic raytrace, three HDR container and five arc
extension cases. No lint suppression or weakened input validation was added.

Relevant selected tests pass across format/resources, IO, kernel profiles and
faces, engine rendering/components/configuration/parameters/motion/sketches,
observer isolation, UI rendering/navigation and sketch solving. This includes
126 gateway, 76 MCP, 499 renderer and 136 GPU unit cases; existing ignored tests
remain ignored. Targeted gateway path/read-gate groups pass after their final
edits. CLI discovery/quiet mode, command help, headless GPU refusal and all 24
browser-app cases pass. Native workspace Clippy with all targets, 13-crate Wasm
compatibility, scoped Wasm Clippy, formatting, licenses, assets (789 files), icon,
layer, catalog-order and UI-container gates pass. Both browser clients and native
release binaries build. This is selected validation rather than a complete
geometry-suite rerun.

All ten required actual software-OpenGL captures and 12 stand-up-offer UI cases
pass. Real browser API modelling/undo/redo, DXF, bounded queues/errors and tab
handling pass; every real-site offline/update scenario passes. Actual Chromium
checks the live joined Workspace, initially collapsed groups, compact 28-pixel
folder actions, PNG thumbnails and an independent native copy in browser CAD
0.22.0. The source design remains byte-identical after the handoff.

A fresh-volume candidate passes MCP modelling/PNG/STEP, independent sessions,
authentication/origin/path/revision checks, logging, restart/reopen, Workspace
push/metadata/thumbnails/handoffs, remembered login/revocation, read-only
observation and deletion/ZIP checks. The 256-MiB ZIP starts in 8 ms with measured
RSS growth of 128 KiB; integrity, Unicode/empty/nested entries, backup exclusion,
abort release and concurrent write leases pass. SDK 1.32.1 opens legacy format 13
and previous native format 35, preserving parameters, 24000 mm3 volume, original
bytes and named split-face centroids. New format-36 saves pass ZIP CRC checks,
including a captured HDR resource that reopens and renders through its saved
setup. Real CPU HDR/PNG rendering, nested-source confinement, render-job session
isolation, output revisions, coalesced parameter batches, alias/extraction guards
and BOM/DXF outputs pass. CPU EXR refusal leaves no output file. Private evidence
and screenshots stay under ignored `target/upstream-ac53fc1e-20261025/`.

New saves require a newer reader: back up server files and separate browser
designs before updating, and keep the previous image/pre-update files for
rollback. The canonical Unraid XML and original app icon match the catalog;
its permanent product Overview is unchanged. Publication, archive and local
runtime results follow below. No Unraid installation or nginx/DNS change is
performed.

A pre-push fetch observed 20 later upstream commits through `bbc3aa43`; they are
deferred to the next fixed-snapshot update. The validated target remains `ac53fc1e`.

Publication passed [container workflow 40181250565](https://github.com/denara/solidcraft-unraid/actions/runs/40181250565)
from validated merge/source `c15fa4a460ff1830f7ae5bb3364e59c2ced939bf`. Its fresh image passed MCP modelling,
PNG/STEP export, authentication/origin/path checks, independent sessions, restart
persistence, Workspace revisions/push/handoffs, project binding, read-only
observation, deletion/ZIP streaming, remembered-login restarts and logging/privacy
before publication. Public Linux amd64 tags are
`ghcr.io/denara/solidcraft-unraid:latest` and immutable
`sha-c15fa4a460ff1830f7ae5bb3364e59c2ced939bf`. Anonymous pulls with an empty client configuration and an
anonymous registry manifest confirm source labels, architecture, equal image
identities and digest `sha256:faa676bb8a46453b9f323a82e70e0dbeb0047358e041a949142db0d58d94be56`.

Archive: `target/solidcraft-unraid-upstream-ac53fc1e-c15fa4a4.tar`, 172590592 bytes,
tagged `solvecraft-unraid:upstream-ac53fc1e-c15fa4a4`.
SHA256: `ee9270131a5abe44d9be6f999c7101b3ed634c1931126d27eb3789ea276bba19`.

A private data/configuration backup passed archive integrity checks before the
local runtime was refreshed to the immutable public image. Health, authenticated
SDK modelling/PNG, read-only reopening of the public 24000 mm3 fixture with
unchanged bytes, browser-cookie login/logout, metadata, push and web assets pass.
The data volume, token, origins, port, identity and resource/security settings
remain unchanged. The sole local test container `solvecraft-solvecraft-1` is
healthy at 0.22.0, `http://localhost:8781/`. The previous 0.21.0 image is retained
as `solvecraft-unraid:rollback-before-upstream-ac53fc1e-20261025`.
8 inactive build/check containers and the unused candidate were removed after
label/image/workspace-mount/activity checks and diagnostic preservation. All
volumes, reusable build images, caches, private backups and the rollback image
remain; no global prune was used.

Post-publication comparison confirms catalog main `98f194ce87ad4dcab8892a6a51d8bd5b40744050`
already has byte-identical canonical XML and the original app icon. No catalog
commit or new CA submission/agreement is needed. The final upstream fetch still
points to `bbc3aa43`, 20 commits beyond this fixed snapshot; these remain
for the next validated update.

To install on Unraid, save active work, back up server files and independent
browser designs, update the existing container while retaining its data/token/
settings and reload the browser. Keep pre-update files for rollback: the previous
build cannot open newly saved format-36 designs. This task did not install on
Unraid or change nginx/DNS.

## 2026-10-24: upstream 0.21.0 with preserved workspace and scoped MCP aliases

Selected exactly one upstream snapshot, `807e367bdb03210dba188118fe000acd0a4b3725`,
150 commits after validated `edf57cec`. The sole branch `codex/unraid-mcp-web`
began clean and synchronized at `44378d02`; fetched fork main remains an ancestor.
Upstream CAD features and changes belong to the
[original project](https://github.com/tangency-labs/solidcraft). This container
integration creates no application release, release tag or Unraid installation.

Merge resolutions retain private-file ignores, the gateway, independent browser
handoffs, observer isolation and upstream native-menu/browser-navigation behavior.
Existing omissions of unsafe native platform bridges remain. Observer snapshots
keep cold display/contact caches; the new immutable motion-trace cache is shared
without sharing mutable editor locks. The gateway explicitly starts `--headless`
workers, preserving independent network sessions despite upstream desktop discovery.
New batch tool aliases are normalized before path/project/revision preflight.
`component.extract` destinations and `component.replace_with_link` sources now
participate in the same confinement and shared file gate; extraction cannot bypass
strong overwrite revisions. Regressions cover nested aliases, recovery denial,
traversal, project binding and unchanged conflicting file bytes.

The new square-theme search test intentionally discards an egui frame without
applying texture uploads. Explicitly clearing those deltas fixes its debug-only
harness panic while retaining every geometry assertion. The failing case and all
remaining selected UI groups pass; production drawing behavior is unchanged.
The SDK proof accepts the new skill-reference tool's valid plain Markdown reply
alongside JSON tool replies. No application JavaScript or runtime dependency was
added by this integration. Upstream cadmpeg 0.6.3 and new dependency metadata were
reviewed: new packages are permissively licensed; only fcstd/rhino/step codecs are
enabled. Shipped notices were regenerated with gateway coverage.

Relevant checks pass: 125 gateway, 75 MCP, four CLI discovery/quiet-mode, 39 format,
138 IO and 24 browser-app cases, plus selected kernel intersection/face-source,
hollow/revolve, engine frame/component/extraction/motion/joint/sketch/hole,
observer-cache and sketch-offset regressions. Changed UI groups cover preferences,
themes, parameters, documents, selection, timeline, navigation, frame/hole dialogs,
dimensions, viewport overlays and bounded device previews. Existing ignored cases
remain ignored. Native workspace Clippy, changed-test Clippy, scoped Wasm Clippy,
13-crate Wasm compatibility, formatting, licenses, assets (462 files), icons
(290 masters), layers, catalogs and UI-container gates pass. Both browser clients
and release CLI/gateway binaries build. This is targeted validation, not a rerun
of the complete geometry suite.

All 28 GPU unit cases and nine required actual software-OpenGL captures pass.
The real browser API proves modelling/undo/redo, bounded queues/errors and browser
Ctrl+Tab handling; all real-site offline/update scenarios pass. Actual Chromium
verifies the joined live Workspace, initially collapsed groups, compact folder
actions and PNG thumbnails, and opens the migrated native model in the independent
0.21.0 browser app. Server bytes remain unchanged after the browser handoff.

A fresh-volume candidate passes real MCP modelling/PNG/STEP, independent sessions,
authentication, project/path/origin/revision checks, logging, restart/reopen,
Workspace push/metadata/thumbnails/native handoff, remembered login/revocation,
read-only observation and deletion/ZIP checks. The 256-MiB ZIP starts in 8 ms with
measured RSS growth of 128 KiB; integrity, Unicode/empty/nested entries, backup
exclusion, abort cleanup and write leases pass. SDK 1.32.1 opens legacy format 13
and previous native format 31, preserving parameters, 24000 mm3 volume, original
bytes and named split-face centroids. New native format-35 saves pass ZIP CRC
checks. Actual SDK calls prove batch aliases and component extraction enforce
path/revision protection, and verify the new pending and bundled-reference tools.
BOM/DXF output guards remain covered. Private evidence stays under ignored
`target/upstream-807e367b-20261024/`.

New saves require a newer reader: back up server files and separate browser designs
before updating, and keep the previous image/pre-update files for rollback. The
original upstream app icon is mirrored exactly into the canonical Unraid asset;
the product Overview remains unchanged. Source/image publication, archive checksum,
local runtime refresh and catalog icon synchronization are recorded after their
final checks. No Unraid installation or nginx/DNS change is performed.

A pre-push fetch observed four later upstream commits through `8b65d41b`; they are
deferred to the next fixed-snapshot update. The validated target remains `807e367b`.

Publication passed [container workflow 40077973605](https://github.com/denara/solidcraft-unraid/actions/runs/40077973605)
from validated merge/source `e17621c17700073031573087203449b3a0de3134`. The fresh CI image passed real
MCP modelling/PNG/STEP, authentication/origin/path checks, independent sessions,
restart persistence, Workspace revisions/push/native handoffs, project binding,
read-only observation, deletion/ZIP streaming, remembered-login restarts and
operational logging/privacy before registry publication. Public Linux amd64 tags:
`ghcr.io/denara/solidcraft-unraid:latest` and immutable
`sha-e17621c17700073031573087203449b3a0de3134`. Anonymous pulls using an empty client configuration and
an anonymous registry manifest verify source labels, architecture and equal image
identities. Registry digest:
`sha256:8fefc9275b5d666360c7c1fd3407e65f9472ffd319bc6c8d7f5dd7ddd7896aee`.

Archive: `target/solidcraft-unraid-upstream-807e367b-e17621c1.tar`, 164232192 bytes,
tagged `solvecraft-unraid:upstream-807e367b-e17621c1`.
SHA256: `47ce6ad46858719e0807b8a17394f3ae895e368425f29d7c06fc03224b073032`.

A private data/configuration backup passed archive integrity checks before the
local development runtime was refreshed to the immutable public image. Health,
authenticated SDK modelling/PNG, read-only reopening of the known public 24000 mm3
fixture with unchanged bytes, browser-cookie login/logout, metadata, push and web
assets pass. Data volume, MCP token, origins, ports, identity and resource/security
limits remain unchanged. The sole remaining local test container
`solvecraft-solvecraft-1` is healthy at 0.21.0, `http://localhost:8781/`.
The previous 0.20.0 image is retained as
`solvecraft-unraid:rollback-before-upstream-807e367b-20261024`.
Four inactive build/check containers and the unused candidate were removed after
label/image/workspace-mount/activity checks and diagnostic preservation. All
volumes, reusable build/toolchain images, caches, private backups and the rollback
image remain. No global prune was used.

After image publication, catalog main `98f194ce87ad4dcab8892a6a51d8bd5b40744050` synchronized the
original canonical app icon and updated its provenance. The canonical XML is
unchanged; profile, license and other metadata are preserved. No new CA submission
or agreement was needed. The final upstream fetch still points to `8b65d41b`, four
commits after this fixed snapshot; these remain for the next validated update.

To install on Unraid, save active work, back up server files and independent
browser designs, update the existing container while retaining its data/token/
settings and reload the browser. Keep pre-update files for rollback: the previous
build cannot open newly saved format-35 designs. This task did not install on
Unraid or change nginx/DNS.

## 2026-10-23: upstream 0.20.0 with preserved observer and browser isolation

Selected exactly one upstream snapshot, `edf57cec293dcea301201f1d5173b33e16351466`,
24 commits after validated `3d3dd274`. Sole branch `codex/unraid-mcp-web` began
clean and synchronized at `8b0dcfe9`; fetched fork main is an ancestor. Upstream
features and changes remain documented by the
[original project](https://github.com/tangency-labs/solidcraft). This container
update creates no application release, release tag or Unraid installation.

Conflicts in agent instructions, native app imports and session scratch state
retain the integration rules and upstream behavior. The new unsafe Windows
HID-discovery bridge is omitted, preserving existing safe enumeration and Linux
HID behavior. New contact-mesh caches remain shared by ordinary scratch previews,
but observer snapshots get a separate cold cache. A regression holds the editing
cache lock and proves observation does not wait on it. Existing isolated display
caches and the bounded STEP placement copier are preserved.

Two new native-only deferred/apply enum variants and match arms now have platform
guards matching their constructors. Strict Wasm checks pass without suppressing
warnings or changing synchronous browser behavior. Two new headless UI tests
explicitly clear discarded texture uploads, retaining all text/click/layout
assertions. These harness corrections do not change shipped application behavior.
No new runtime dependency or toolchain change; the existing proc-macro2 addition
is test-only. Shipped licenses were regenerated and checked.

Targeted checks pass: 123 gateway, 60 MCP, 37 format, three simplification,
26 native-design IO, 70 STEP and 17 IGES cases, plus relevant immutable-ID,
construction-axis, motion/contact, offset-plane, sketch-edit and placed-mirror
regressions. Mesh-size, ahead-evaluation and cold observer-cache cases pass.
Changed UI groups include 92 UI-kit, 16 colour-vision, 12 viewport-overlay,
four frame-rate and nine import-orientation cases; all 23 browser-app tests pass.
Existing ignored cases remain ignored. The native desktop entry point checks
with all targets. Native/scoped Wasm Clippy, 13-crate Wasm compatibility, formatting,
licenses, assets, icons, layers, sorted catalogs and UI-container gates pass.
Release gateway/CLI binaries and both browser clients build.

All 21 GPU unit cases and eight actual required software-OpenGL captures pass,
including order-independent transparency and rejected-pipeline error handling.
The real browser API proves modelling, undo/redo, bounded queues and errors;
all real-site offline/update scenarios pass. Actual Chromium verifies the live
joined Workspace, collapsed initial groups, compact actions and an independent
migrated design in the 0.20.0 browser app. Server bytes remain unchanged afterwards.

A fresh-volume candidate passes MCP modelling/PNG/STEP, authentication,
project/path/origin/revision separation, logging, restart/reopen, Workspace push,
metadata, thumbnails, native handoff, remembered login, observation and file actions.
A 256-MiB ZIP starts in 9 ms with measured RSS growth of 256 KiB; backup exclusion,
integrity, abort cleanup and write leases pass. SDK 1.32.1 opens legacy format 13
and previous native format 30, preserving source bytes, parameters, 24000 mm3
volume and named split-face centroids. New format-31 saves pass archive CRC checks.
Construction-axis migration and BOM/DXF output confinement/revisions remain covered.
No new file-writing command/output set was introduced. Import-header tests use
analytic SolidCraft exports and synthetic metadata, never commercial CAD data.
Screenshots, public fixtures and diagnostics stay in ignored
`target/upstream-edf57cec-20261023/`. Canonical XML/icon blobs are unchanged.

Validated merge `8d9ebd25ca2bbd5d3578b5a3898d4dfc51b89cfe` remains in published
history. Final tested source `82f82a23ed59b91890cee8ca29fbf79896b0a3dc` includes the
follow-up restoring the original UTF-8 text in one test fixture; the targeted
existing case and formatting pass. The exact
[container workflow 39923092497](https://github.com/denara/solidcraft-unraid/actions/runs/39923092497)
passed all image checks before publishing `ghcr.io/denara/solidcraft-unraid:latest`
and immutable `sha-82f82a23ed59b91890cee8ca29fbf79896b0a3dc`. Anonymous pulls with an
empty client configuration verify Linux amd64, matching source labels and equal
image identities. Public registry digest:
`sha256:49c5b3fbeb4548a757616768339c6472f837ba0cec418b8fc234a0ab0758db50`.

The verified image is exported as
`target/solidcraft-unraid-upstream-edf57cec-82f82a23.tar`, tagged
`solvecraft-unraid:upstream-edf57cec-82f82a23`, 160353792 bytes.
Archive SHA256: `11d4c324b0ee3472f2e6a1ca3d15baa5122fcd3d3dc73aba04fc142025c67032`.
A private data/configuration backup passed archive integrity checks before the
local test runtime was refreshed. Health, authenticated SDK modelling/PNG,
read-only public-model reopen with unchanged original bytes, browser cookie login,
push, saved-model details and independent web assets pass. Data volume, MCP token,
origins, ports, identity and resource/security settings remain unchanged. Only the
healthy local development runtime remains at `http://localhost:8781/`. The owned
inactive candidate was removed after saving diagnostics, without deleting any
volume, build cache or backup; the previous image is retained for rollback.
Canonical XML/icon blobs match fetched catalog main
`72852d1109f091ff4e8979649ae62c277264d962`, so no catalog commit is needed.
Final upstream fetch still points to selected `edf57cec`. Unraid installation
remains the user's separate step; nginx and DNS were not changed.

## 2026-10-22: upstream 0.19.0 with all published integration features

Selected exactly one upstream snapshot, `3d3dd27439995f37eaed1feaa1c53a0e42d2fe39`,
45 commits after validated `e9490093`. The sole integration branch
`codex/unraid-mcp-web` began clean and synchronized at `2be5b67b`; fetched fork
main is an ancestor. Docker Desktop was unavailable at the scheduled start; the
same fixed-snapshot update resumed once the development runtime was available.
SolidCraft features and changes remain documented by the
[original project](https://github.com/tangency-labs/solidcraft). This integration
does not publish an application release or install anything on Unraid.

The merge retains the fork's omission of native Windows unsafe bridges, including
the new work-area caller, and preserves upstream's completion-cache cleanup.
An existing STEP regression exposed a generic placement copier rejecting a valid
periodic cylinder seam. Private body placement now uses the fork's existing
bounded topology-preserving copier, as explicit transforms already did; the
existing parallel preparation test reproduces the failure and passes after this
fix. A conditional context binding avoids an unused-variable warning on Wasm.
Only the two fork package versions were adjusted in the lockfile; dependencies
were not independently upgraded. License regeneration retains gateway coverage.

The real-site offline test driver previously waited for more held downloads than
Chromium's six-connection limit allowed. It now waits for one held request to
establish the failed-download overlap. Its copied real builds also receive one
unique fixture asset, so overlapping-version downloads genuinely overlap instead
of completing immediately because all copied bundle filenames are identical.
These changes affect temporary test fixtures only; shipped app and service-worker
behavior are unchanged. All real-site and stand-in offline scenarios pass.

Relevant checks: 123 gateway, 60 MCP, 36 document-format, 26 native-design IO,
ten file-command, 11 placed-mirror, 14 view-DXF, 70 STEP, 16 IGES, 56 tessellation,
eight completion, five window-fit, two CLI-help and 23 browser-app tests pass
(existing ignored cases remain ignored). GLSL and eight actual software-OpenGL
captures, document/kernel observer-cache regressions, native/scoped Wasm Clippy,
13-crate Wasm compatibility, formatting, licenses, assets, icons, layers, sorted
catalogs and UI-container checks pass. Both release browser clients and native
gateway/CLI binaries build.

A fresh-volume candidate passes modelling/PNG/STEP export, authentication,
revision/path/origin separation, immutable projects, restart persistence, logging,
Workspace push/metadata/thumbnails/native handoff, remembered login, read-only
observer and deletion/ZIP checks. The 256-MiB ZIP starts in 9 ms with measured
RSS growth of zero; integrity, Unicode/empty/nested entries, backup exclusion,
concurrent write leases and aborted-download cleanup pass. Real SDK 1.32.1 opens
legacy format 13 and previous native format 29, preserving source bytes, parameters,
24000 mm3 volume and all named split-face centroids on migration to format 30.
Current-view DXF and BOM outputs retain complete path/revision confinement.
Actual Chromium verifies the joined live overview, initially collapsed groups,
compact folder actions and an independent browser copy of the migrated design.
Screenshots, public fixtures and diagnostics stay in ignored
`target/upstream-3d3dd274-20261022/`.

Validated merge source `474107be42d20c7f68fcc368514ee4cf83233cb6` is published on
`codex/unraid-mcp-web`, preserving both parent histories. The exact
[container workflow 39749624219](https://github.com/denara/solidcraft-unraid/actions/runs/39749624219)
passed its image checks before publishing `ghcr.io/denara/solidcraft-unraid:latest`
and immutable `sha-474107be42d20c7f68fcc368514ee4cf83233cb6`. Anonymous pulls using
an empty client configuration, Linux amd64, matching source labels and equal image
identities were verified. Public registry digest:
`sha256:9f7f6a5894b7a5e499234046e0a46751bc663b9d73d5aa69fcc487bd1deed94e`.

The verified image is exported as
`target/solidcraft-unraid-upstream-3d3dd274-474107be.tar`, tagged
`solvecraft-unraid:upstream-3d3dd274-474107be`, 159698432 bytes.
Archive SHA256: `1dede9592eb5e2a910d2fee006ebf5357ad705e03d3b363a6d16ce82e6f0dac7`.
The private data/configuration backup passed archive integrity checks before the
local runtime was refreshed. Health, authenticated SDK modelling/PNG, read-only
public-design reopen with unchanged original bytes, browser cookie login, push,
saved-model details and independent web assets pass. Data volume, MCP token,
origins, ports, identity and resource/security settings remain unchanged. Only
the healthy local development runtime remains at `http://localhost:8781/`.
The owned inactive candidate was removed after saving diagnostics; no volumes,
build caches or backups were deleted, and the prior image remains tagged for
rollback. Canonical XML/icon blobs still match fetched catalog main
`72852d1109f091ff4e8979649ae62c277264d962`; no catalog commit is needed. Final
upstream fetch still points to the selected `3d3dd274`. The daily 09:00 task stays
active. Unraid installation remains the user's separate step; nginx and DNS were
not modified.

## 2026-10-21: joined Workspace overview and usable ZIPs after native saves

Preserves validated upstream `e94900933dafd63e2b32594afbdc879ecd64d2f7`
and all published 0.18.2 integration features; no additional upstream merge or
design-format change. Search and the four live counters now form one continuous
panel with subtle dividers, four/two/one columns on desktop/tablet/mobile. The
filter form remains outside the replaced live fragment, preserving focused,
unsubmitted search text and the user's open folders during server-push updates.

Native saves create a `.solidcraft.bak` sibling. Previously this normal backup
blocked the entire folder ZIP, despite being absent from the Workspace listing.
Archives now use that listing's auxiliary-name exclusions, independent of search
filters: backup, temporary and hidden entries are omitted without reading their
contents. The interface explains the policy, and the response reports the number
of omitted entries. Discovered exclusions still consume bounded manifest budgets.
Invalid visible paths, excessive nesting, links and special files remain rejected;
streaming, leases, cookie/Origin checks and final revision validation are retained.
Deletion deliberately uses the complete strict manifest, never this filtered set.

Relevant validation: 123 gateway tests, formatting and Clippy pass. A fresh-volume
candidate passes actual MCP modelling/export, Workspace revision/authentication,
live updates and the expanded action proof. Two actual native saves generate the
automatic backup; a 256-MiB streamed ZIP contains only the allowed files, Unicode
and empty folders. First bytes arrive in 25 ms and measured RSS growth is 640 KiB;
abort, conflicting writes, protected deletion and live inventory checks pass.
Actual HTTPS Chromium verifies four/two/one-column layouts, preserved focused
search and open folders across a real SSE file update, and a native ZIP click from
a filtered view: all allowed project members pass CRC, with no backup included.
Screenshots and diagnostics remain private in ignored
`target/workspace-overview-backups-20261021/`.

Validated source `4d2884b3c6c181e30ffce950ec268c44551cabc3` is published on
`codex/unraid-mcp-web`. The exact [container workflow 39635014607](https://github.com/denara/solidcraft-unraid/actions/runs/39635014607)
passed all image checks before publishing `ghcr.io/denara/solidcraft-unraid:latest`
and immutable `sha-4d2884b3c6c181e30ffce950ec268c44551cabc3`. Anonymous pulls with
an empty client configuration, matching Linux amd64 source labels and registry
digest were verified: `sha256:5a504c00244d6cecd786a00b738ce0852393202634d5ac0d13c6770eab768035`.

The verified image is exported as
`target/solidcraft-unraid-overview-backups-4d2884b3.tar`, tagged
`solvecraft-unraid:overview-backups-4d2884b3`, 159208448 bytes.
Archive SHA256: `cd80ac3a72f3c78960546f1af59b910e50209eb7936138098971583dc478377b`.
A private data/configuration backup and previous-image rollback were prepared
before refreshing the local test runtime. Health, authenticated SDK modelling/PNG,
read-only public-design reopen with unchanged original bytes, browser cookie login,
push and independent web assets pass. Volume, token, origins, identity and resource/
security settings are unchanged. The single local runtime remains available at
`http://localhost:8781/`; the owned, inactive candidate was removed after saving
diagnostics, without deleting any volume, cache or backup. Canonical XML/icon blobs
match fetched catalog main `72852d1109f091ff4e8979649ae62c277264d962`; no catalog
commit is needed. Fetched upstream main `728f753b` remains a separate future update.
Unraid data/settings were not modified; installation remains the user's step.

## 2026-10-21: Workspace ZIP downloads show errors instead of saving HTML

Preserves validated upstream `e94900933dafd63e2b32594afbdc879ecd64d2f7` and the
published 0.18.2 integration. No new upstream snapshot or CAD/file-format changes.
The folder link previously forced `download` even for HTML login, origin or manifest
errors, allowing the browser to offer a misleading `.htm` file. Successful archives
already supplied a ZIP content type and UTF-8 attachment filename. The link now lets
the server select attachments and opens failures visibly in a separate tab, retaining
the live Workspace and folder choices. Origin denials additionally log a fixed reason
code at `workspace_zip`; their checks and cookie-only authentication are unchanged.
No proxy, DNS or Unraid runtime settings were modified.

Relevant validation: 121 server regressions, formatting and gateway Clippy pass.
Tests assert attachment MIME/filename, native navigation without Origin and continued
rejection of cross-site, mismatched-host and invalid-Origin requests with safe audit
codes. A fresh-volume candidate passes MCP modelling/export, restart/reopen, Workspace
revisions, push, thumbnail/handoff, observer, remembered-login and ZIP/deletion checks.
The action script now verifies ZIP link markup, visible denied responses and real
attachment headers. An actual HTTPS Chromium click downloads and independently checks
`Demo-ZIP.zip`; a rejected disposable folder opens its error visibly, creates no HTML
download and retains the original Workspace/folder state. Public-safe screenshots and
all diagnostics remain in ignored `target/workspace-zip-download-20261021/`.

Validated source `80c56ca891abe989904a77acdf841e59022b2092` is published on `codex/unraid-mcp-web`.
The exact [container workflow 39626087876](https://github.com/denara/solidcraft-unraid/actions/runs/39626087876) passed before
publishing `ghcr.io/denara/solidcraft-unraid:latest` and immutable
`sha-80c56ca891abe989904a77acdf841e59022b2092`. Both pull anonymously with an empty credential
configuration; source labels, Linux amd64 and equal image identities were verified.
Published digest: `sha256:e4db6e70c549f3372b2a38ddddeded3ad9f9886f00ac855bdcfd6fe89957640a`.

The verified registry image is exported as `target/solidcraft-unraid-zip-browser-fix-80c56ca8.tar`, tagged
`solvecraft-unraid:zip-browser-fix-80c56ca8`, 159200768 bytes.
Archive SHA256: `c93effb56968aa04635b88adeab98476ad19bf980e1626d5a00b69d15e95a091`.
A private data/configuration backup and rollback image were retained before refreshing
the local test runtime. Health, authenticated SDK modelling/PNG, read-only public-design
reopen, unchanged original file bytes, browser cookie login, push and independent web
assets pass. Data volume, token, origins, identity and resource/security settings remain
unchanged. The single local runtime remains at `http://localhost:8781/`; the owned,
inactive ZIP candidate was removed after saving diagnostics. No volumes or caches were
deleted. The unchanged canonical catalog template matches fetched catalog main
`72852d1109f091ff4e8979649ae62c277264d962`, so no catalog commit is needed.
Unraid installation remains the user's separate step. Later upstream main `728f753b`
was observed and deferred to the next upstream update, preserving this fixed baseline.



## 2026-10-21: upstream 0.18.2 and compact Workspace folder actions

Selected exactly one upstream snapshot, `e94900933dafd63e2b32594afbdc879ecd64d2f7`,
157 commits after the validated `e9b1a077` baseline. The single integration branch
`codex/unraid-mcp-web` began clean and synchronized at `02b826ae`; fetched fork
main is an ancestor. All published merge history and integration features remain.
The original project now redirects to
[tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft); its CAD
features and changes remain documented there. This is container packaging, not
an application release or an Unraid installation.

Real-folder ZIP/delete actions now sit in a compact bar immediately below the
project summary and above the table headings. The redundant folder explanation
and repeated project name are removed. Actual subfolders retain explicit relative
names and accessible targets; virtual groups have no folder actions. The existing
view regression covers this order, targets and collapsed initial state. Confirmation,
revisions, active-project protection, streaming and live updates are preserved.

Merge conflicts retained fork publication/privacy rules, quiet CLI startup plus
new parameter checks, browser disk/font changes and native-copy handoff. Upstream's
R32Uint ambient occlusion replaces the older RGBA8 workaround; the retained GLSL
regression and eight actual required software-OpenGL captures pass. A new lazy
body-outline cache is isolated in observer snapshots; its cold-cache regression
passes. Equivalent Option/match corrections in the rewritten upstream dialogs
satisfy Rust1.95 Clippy without changing behavior. Only local fork package versions
were adjusted in the merged lockfile; unrelated dependencies were not upgraded.
Shipped licenses were regenerated with the gateway, Workspace and IBM Plex notices.
Unmodified upstream OFL text is preserved; the fork diff passes whitespace checks.

No new file-writing command was introduced in this range. New cache/compressed-source
saves retain their confined output. BOM, linked-source reads, immutable project binding,
revision checks and folder leases remain protected. The real SDK verifies the new
command-schema and running-work queries. Existing batch/observer behavior remains covered.

Relevant checks pass: 120 gateway, 60 MCP, two document and two kernel observer-cache,
34 engine schema, 23 browser-app and one CLI parameter test; 26 native-container IO,
35 document-format, ten file-command and 18 changed 3MF parser tests; GLSL translation
and eight actual GPU captures. Native/scoped Wasm Clippy, 13-crate Wasm compatibility,
formatting, 436 attributed assets, icons, layers, sorted catalogs and licenses pass.
Both Trunk release builds, the real browser API/queue proof and all 20 offline/update
scenarios pass. No blanket CAD suite was repeated.

A fresh-volume loopback candidate passes actual 24000 mm3 modelling, PNG/STEP, separate
sessions, authentication/origin/path/project guards, restart persistence, logging,
Workspace revisions, remembered login/logout across restarts, SSE, metadata/thumbnails,
one-use handoff and read-only observer isolation/revocation. Confirmed deletion and
ZIP streaming pass: first bytes in 16 ms for 256 MiB, with 128 KiB measured server
RSS growth. All six ZIP entries pass independent CRC checks. Conflicting writes are
rejected, unrelated MCP work continues and aborted transfers release their leases.
Only disposable candidate data was deleted.

The actual Workspace bar measures 28.39 px and contains only its two actions. Two
browser tabs receive a new public file by push and retain their open folder. The
delete popup still names its exact path and content count; it was cancelled. Embedded
browser capture timed out, so the original repository Chrome test harness captured
the actual candidate in Docker, including its independent 0.18.2 CAD copy. No HTML/CSS
mock was substituted. The one-use fragment was consumed and the server file remained
byte-for-byte unchanged. Screenshots and evidence stay in ignored
`target/upstream-e9490093-layout-20261021/`.

Public legacy format13 and previous-container format28 designs reopen with unchanged
parameters and 24000 mm3 volume, round-trip and export STEP. New saves use `solidcraft/29`;
previous builds cannot read these files. Save active work and back up server files and
independent browser designs before updating Unraid; retain a prior image and old files
for rollback. No automatic file migration or nginx/DNS change is performed.

Validated source `529177c0ed3e29e1fcd364e88c680f97608f5c19` is published on `codex/unraid-mcp-web`.
The exact [container workflow 39568562688](https://github.com/denara/solidcraft-unraid/actions/runs/39568562688) passed its fresh-image
modelling, PNG/STEP, authentication, isolation, project/revision, Workspace live/observer,
ZIP/deletion and login/restart gates before pushing the image. Public Linux amd64 tags:
`ghcr.io/denara/solidcraft-unraid:latest` and immutable
`sha-529177c0ed3e29e1fcd364e88c680f97608f5c19`. Both pulled anonymously using an empty Docker credential configuration;
source labels, architecture and equal image identities were checked. Independent anonymous
registry access confirms digest `sha256:9bf822f55002286295e74715310ce935832e89a38c2dd8b3abff2d2d9c4aac49`.

Archive: `target/solidcraft-unraid-workspace-layout-529177c0.tar` (159205888 bytes), with own tag
`solvecraft-unraid:workspace-layout-529177c0`.
SHA256: `db0e3d24b3fa51e8aea11351b5a52856f704a5e5d6d169db7213547b348d7830`.

The sole surviving local test container `solvecraft-solvecraft-1` is healthy on the
immutable public image. Its data/configuration were backed up privately, and the same
data volume, MCP token, complete environment, user, ports/origins and resource/security
limits were verified unchanged. Authenticated SDK calls, RAM-only 4000 mm3 modelling/PNG,
read-only reopening of the known public 24000 mm3 fixture with unchanged source bytes,
Workspace cookie login/logout, metadata/SSE and browser assets pass after replacement.
No real saved file was overwritten. The idle owned candidate was removed after verifying
its labels, image, volume and absence of active CAD/build work, with diagnostics retained.
No volume was deleted. Build containers removed themselves; toolchain images/caches,
private backups and `solvecraft-unraid:rollback-before-layout-20261021` remain.

Canonical XML and original icon remain identical to `denara/unraid-templates` main
`72852d1109f091ff4e8979649ae62c277264d962`; no catalog commit or CA resubmission is needed.
The Overview remains a permanent description of this unofficial integration, with
upstream changes linked and only this fork's additional features listed separately.
Final fetch observed later upstream `55587f4ac46ded0411e7e77a91e27e0e760ab5c7`; it is deferred to the next fixed-snapshot update.
To install, save active work and back up server files and independent browser designs,
update the existing Unraid container while retaining its data/token/settings, then reload
the browser. Keep old design copies for rollback because new format29 files cannot be
read by the previous build. No Unraid deployment, nginx/DNS change, application release,
release branch/tag or automatic file migration was performed.

## 2026-10-20: upstream integration and confirmed Workspace file management

Selected exactly one upstream snapshot, `e9b1a077d7e33420791791c651f2e293962a2da1`,
and merged it into `codex/unraid-mcp-web`, preserving all published integration
history and the HTTP gateway, browser CAD, project binding, remembered logins and
live model observer. `origin/main` was fetched and is already an ancestor. The
starting integration/source branch was `59856f90`; the previous upstream baseline
was `5122b98a`. SolidCraft remains version 0.16.2; this is container integration,
not an upstream application release.
Later upstream movement to `8a562f27` was observed after validation began; it is
reserved for a subsequent update and was not mixed into this fixed snapshot.

Workspace now offers explicit file/real-folder deletion with a five-minute,
cookie-bound confirmation, exact path, file/subfolder counts and total bytes.
CSRF, exact Origin/Host checks, strong content revisions and the shared HTTP/MCP
file gate reject stale or conflicting deletion. Active MCP projects/current files
and ongoing file operations are protected. Virtual root groups have no bulk action.
Real nested and empty folders appear in the bounded, live inventory. The read-only
model observer and independent browser CAD retain their existing behavior.

Real folders download as Rust-generated ZIP64 streams with safe Unicode relative
names, nested/empty directories and empty files. Stored entries avoid compression
work on already compressed CAD/images. A two-chunk bounded channel provides actual
backpressure; no full archive buffer or server-side ZIP spool exists. Path leases
reject matching HTTP/MCP writes while unrelated projects continue working. Limits
are two downloads, 2048 entries, 1 MiB of names and 16 GiB uncompressed data; body
authorization, stall/disconnect handling and final source checks reject incomplete
or changed archives. Reserved/hidden paths, symlinks and special files are rejected.
The explicit deletion exception and new proof command are recorded in AGENTS.md.

Integration review added the new `assembly.bom` CSV/JSON destination to revision
preflight, confined `component.relink` paths and serialized linked-source reads
without granting save revisions. New upstream placed-mesh/plan caches and clearance
caches remain isolated in observer snapshots. The omitted driver bridge accepts its
new callback signature while continuing to return Unsupported without callbacks or
threads. A Rust1.95 Clippy boolean simplification is equivalent for all 16 truth
combinations. Generated shipped licenses cover the merged dependency graph.

Relevant checks passed: 120 gateway tests; two document observer-cache tests; two
kernel observer-cache tests; five worker observer tests; four workspace telemetry
tests; nine BOM tests; the omitted-driver regression; native/Wasm Clippy, 13-crate
Wasm compatibility, formatting, assets, icon standards and 15 icon-tool tests,
layers, sorted catalogs and licenses. The entire CAD test suite was not repeated.
The isolated container passed modelling/PNG/STEP at 24000 mm3, restart persistence,
MCP/session/project/path/origin safety, logging, file revisions, Workspace push,
metadata/thumbnails/native handoff, observer isolation/revocation and remembered
login/logout across two restarts. The local login test now accepts an explicitly
identified candidate task/image while retaining its volume, loopback, isolation,
credential and identity safeguards.

The new isolated file-action proof validates deletion, stale confirmations,
CSRF/Origin protection, active sessions, parallel writes, independent MCP saves,
ZIP integrity, Unicode/empty/nested/large content and abort cleanup. First ZIP bytes
arrived in 7 ms during a 256 MiB transfer; measured server RSS grew by 128 KiB
(from 9715712 to 9846784 bytes). Python's independent ZIP decoder verified CRCs for
all six entries (268435469 uncompressed bytes). The real browser confirmed initial
collapsed folders, the exact folder confirmation/cancel flow, individual file
deletion and automatic removal in another tab while retaining its open folder.
The actual browser CAD app opened the saved public model as an independent copy;
the server design hash remained unchanged. Public-safe screenshots and proofs stay in ignored
`target/upstream-e9b1a077-workspace-20261020/`.

The real MCP SDK reopened public legacy format13 and previous-container format28,
saved/reopened the migrated design, retained parameters and 24000 mm3 volume,
exported STEP and verified BOM path/revision rejection. Original fixture bytes were
unchanged. Only disposable candidate data was deleted; the existing development
runtime was not used for destructive tests.

Source `e75ca79677221d1a99e893f3005d39be4e57fcba` is published on `codex/unraid-mcp-web`.
The exact [SolidCraft Unraid container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/39403273835)
passed its build and all integration gates before publishing both immutable source tag
`sha-e75ca79677221d1a99e893f3005d39be4e57fcba` and `latest` to `ghcr.io/denara/solidcraft-unraid`.
Both tags were pulled successfully with an empty Docker credential configuration;
source labels, Linux/amd64 identity and equal image identities were verified.
Anonymous registry access independently confirmed digest
`sha256:e8eb620754192d001b4fe49638eaaed3e58fdcf13c2074af409222f779fc8af1`.

Public-image archive: `target/solidcraft-unraid-workspace-actions-e75ca796.tar` (155814400 bytes),
containing tag `solvecraft-unraid:workspace-actions-e75ca796`.
SHA256: `80a10ebe449d8497e9ee542b721b3545486d7665847984a7508ddc51a66d5e6e`.
A separate archive of the identical-filesystem locally validated image is retained in
ignored target as an additional development artifact.

The existing local development instance now runs the verified immutable registry
image. Its data and configuration were backed up privately first; the same data
volume, MCP token, identity, port, origins and security/resource limits were preserved.
Docker and HTTP health, authenticated SDK calls, a read-only reopen of the known
public 24000 mm3 fixture with unchanged bytes, RAM-only 4000 mm3 modelling/PNG,
browser login/logout, Workspace metadata/SSE and browser assets passed after replacement.
One completed owned candidate container was removed only after these checks and
ownership/activity verification. No volumes were deleted. Toolchain/build caches,
private backups and the previous image tagged
`solvecraft-unraid:rollback-before-actions-20261020` remain available.

The canonical Unraid Overview describes only the fork's additional features and
retains original authorship and unofficial status. It was synchronized after public
image verification to `denara/unraid-templates` main commit `72852d1109f091ff4e8979649ae62c277264d962`;
profile, license and original icon were preserved. No new CA submission or acceptance
claim was involved. Nothing was installed on Unraid and nginx/DNS were not changed.
Existing Unraid users can now check for and install the container update themselves.


## 2026-10-19: read-only live observation of unsaved MCP models

The first stage from `workspace-live-view-research.md` is implemented on the same
validated upstream snapshot `5122b98a` (0.16.2). Upstream `3b4db52c` was checked and
is reserved for a separate upstream update. Source `ac3689f8b74a4a7b2f3bd7ce378c63d03c655446`
on `codex/unraid-mcp-web` adds **Live-Vorschau ansehen** to active workspace session
cards. Cookie-protected SSE announces actual PNG snapshots of the worker's current
unsaved sketches and solids. Changes appear after completed commands or batches;
the previous picture is marked while a calculation is running. Browser CAD remains
independent, and observation provides no model or camera controls.

Snapshot preparation/rendering runs in a guarded background thread. The observer
preserves the document, camera, undo history, dirty state and saved path; cold
document and kernel instance display caches are isolated from editing. A visual
revision also tracks camera-only changes. Viewers share the latest in-memory image,
bounded to 800 x 500 pixels and 2 MiB, with a global render limit, a minimum two-second
capture interval, a 32 MiB cache budget and four leased image responses. No observation
image or design is written to shared files. Logout/expiry and session termination
revoke image access and end subscriptions. Independent opaque handles do not expose
usable MCP session credentials. Real MCP requests have priority over internal
snapshot exchanges. Oversized or failed previews degrade independently of CAD work.

Relevant validation includes gateway unit tests, five worker observer tests, four
workspace telemetry tests, two kernel instance-cache tests and a document mesh-cache
test; formatting, Clippy with warnings denied, Wasm compatibility, original asset,
dependency-layer and license checks. Additional regressions cover logout-event
delivery under a competing revocation watchdog and bounded backpressure. Isolated
container proofs passed modelling/PNG/STEP (24000 mm3), restart reopening, project
and path boundaries, file revisions, authentication/origins, logging, workspace SSE,
thumbnails/native browser copies and remembered-login persistence. The new observer
proof verifies a real unsaved 30 x 30 x 40 mm sketch/extrusion (36000 mm3), camera-only
updates, shared frames, responsive MCP, preserved files/history and logout/session-end
revocation. Its test harness explicitly clears a deliberate hostile Origin retained
by PowerShell's browser session before subsequent legitimate image requests.

Actual browser evidence shows an unsaved 40 x 30 mm sketch becoming a 20 mm-high body
without reloading, a second body appearing, retained folder choices, successful
close/reopen and an explicit ended state with the image removed. The independent
browser CAD app loads its original sample plate. Public-safe screenshots and proofs
remain under ignored `target/workspace-observer-20261019/`. The design format and
upstream CAD behavior are unchanged; the full CAD test suite was not repeated.

The local development runtime now uses `solvecraft-unraid:observer-local-ac3689f8`,
with the verified source label and exactly the same filesystem layers as the passing
candidate. This local assembly rebuilds the native binaries and workspace Wasm over
the previous passing image, reusing its unchanged CAD-web assets; the publication
workflow builds the complete image from source. Its previous data/configuration was
backed up privately; data volume,
MCP token, origins, identity, ports and security/resource limits were preserved.
Health, authenticated MCP SDK calls, read-only reopening of the known public 24000 mm3
fixture, unchanged fixture bytes, RAM-only modelling/PNG (4000 mm3), browser login,
workspace SSE and browser assets passed after replacement. The completed candidate
container and its temporary image were removed after ownership/activity checks;
volumes, build caches/toolchains, private backups and
`solvecraft-unraid:rollback-before-observer-20261019` remain.

Local-image archive: `target/solidcraft-unraid-observer-local-ac3689f8.tar`
(249916416 bytes), containing `solvecraft-unraid:observer-local-ac3689f8`.
SHA256: `c91d6ffe2505e3e1b6fca200418105d8c7c5767a3758c7a924a924e9a4f86d15`.
This is the locally built and validated image; public registry distribution is
verified separately below.

The exact-source [container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/39286338598)
passed its complete image build and all modelling, persistence, browser-asset,
logging, project/path/revision, workspace, live-observer and remembered-login gates
before publication. GitHub's Actions incident delayed status reporting during the
run; the final successful result and source revision were verified directly.
The immutable tag
`ghcr.io/denara/solidcraft-unraid:sha-ac3689f8b74a4a7b2f3bd7ce378c63d03c655446`
and `latest` were pulled anonymously and verified against the source and Linux/amd64
labels. Public digest:
`sha256:bc5b925e6ec7de2e2ce9f6a8e59fe39709cc41a7dbfcead4aa5ca1150142382c`.

Public-image archive: `target/solidcraft-unraid-observer-ac3689f8.tar` (151697408
bytes), containing `solvecraft-unraid:observer-ac3689f8`.
SHA256: `141ec2caa19a120b9658647438fa3975b70a50f6ae47e06208ac43a130f63ee5`.
The canonical Overview's own-feature bullet was synchronized after verified image
publication to `denara/unraid-templates` commit
`2fad17ba3a09cb946c164a8ffe2692ad7c1b41c2`, preserving profile, license and original icon.
No Unraid installation, nginx/DNS change or application release was made. Install
through Unraid's usual container image-update action, retaining data and credentials,
then reload `/workspace`; save active unsaved drafts before restarting the container.

## 2026-10-19: explicit MCP project folders and workspace organization

This integration update keeps the validated upstream snapshot `5122b98a` (0.16.2)
and changes the HTTP gateway/dashboard only. The separate latest upstream head is
checked but is not merged into this feature change.

New HTTP sessions must call `project_select(name)` before CAD tools. The project
directory is real and immutable for that session; all CAD output paths stay inside
it. Shared HTTP downloads, file listings and revision keys retain their workspace
prefix. Existing files stay in place; explicitly opened workspace sources cannot be
implicitly overwritten outside the selected project. The desktop stdio interface
is unchanged. Clients should reconnect/discover the new gateway tools after updating.

Workspace groups start collapsed, preserve user choices during server-push updates,
and group nested files under their real top-level project folder. Legacy root image
variants follow the longest unambiguous native-model stem. Details distinguish our
derived group from the design's optional stored project property. Session cards show
the selected project. Live viewing of unsaved CAD sessions is researched in
`workspace-live-view-research.md`; no viewer is included.

Local validation: 94 gateway tests; formatting, Clippy with warnings denied, original
asset checks, dependency layers and shipped-license checks. Isolated fresh-volume
container proofs cover sketch/extrusion (24000 mm3), PNG/STEP, project selection,
immutable bindings, paths and nested writes, legacy source preservation, shared-file
revisions, authentication/origins, logging, restart persistence, SSE, remembered login,
protected thumbnails and one-use browser copies. The official MCP client SDK models
36000 mm3 in separate projects. Actual browser checks confirm collapsed initial and
new groups, retained open/closed choices after server pushes, correctly grouped root
PNG variants and a rendered independent CAD copy opened from a real project folder.
Proofs/screenshots remain under ignored `target/workspace-projects-20261019/`.
The original CAD engine/browser sources and native design format are unchanged;
their full test suite was not repeated.

Published source: `f629a6b913396141368638b67fe330c0b660dcff` on
`codex/unraid-mcp-web`. [Container workflow](https://github.com/denara/solidcraft-unraid/actions/runs/39269471101)
passed its fresh image build and modelling, file/project, authentication, logging,
workspace, restart, browser-asset and remembered-login checks before publication.
Both the immutable tag `ghcr.io/denara/solidcraft-unraid:sha-f629a6b913396141368638b67fe330c0b660dcff`
and `latest` were pulled anonymously and have the verified source/amd64 labels.
Digest: `sha256:6f8e3f0c41d47d52ff7aff940143e5537c5edcfd664f9700c2705cbdc3e7e0fb`.

Transfer archive: `target/solidcraft-unraid-projects-f629a6b9.tar` (151432704 bytes),
containing tag `solvecraft-unraid:projects-f629a6b9`.
SHA256: `d43bf7bac6a748fa67adf935cdf1e74c3a9d65025b89ad8c77a273a702bf17f4`.

The local test runtime was backed up privately and refreshed to the immutable public
image, preserving its data volume, token, origins and resource/security settings.
Health, authenticated SDK calls, the known public model's 24000 mm3 measurement,
unchanged saved fixture bytes, RAM-only modelling/PNG, browser login, SSE and web
assets passed after replacement. The completed candidate container and its temporary
image were removed after ownership/activity checks; volumes, build caches/toolchains,
private backups and a previous-image rollback tag remain. The canonical Overview was
synchronized to `denara/unraid-templates` commit `e51d81f`, retaining profile, license
and icon. No Unraid installation, DNS/nginx change or application release was made.
Install through Unraid's normal image-update action, retaining the existing data and
authentication settings, then reconnect MCP clients to discover project selection.

## 2026-10-11: upstream 4af2d06

Advanced the deployment fork from `af536a7907dd4961bb8e01a3208863c013392c58` to the
fixed upstream snapshot `4af2d060073b17d3a6dcea2018ac9490740f8f4e` on
`codex/unraid-mcp-web`, preserving the tested update merge `c8d1f63`. Upstream main still
pointed to this snapshot at the final pre-publication check. The inherited application version remains `0.2.1`;
this development update is not a new application release.

All subsequent manual and scheduled updates use the same `codex/unraid-mcp-web`
working branch. The temporary branch used to prepare this first update was consolidated
into that branch and removed after publication; the tested code and image are unchanged.

Changes include horizontal/vertical constraints on preselected geometry, direct
centerline-to-construction conversion, clearer constraint glyph placement, active
toolbar tool highlighting, a new original logo, camera roll and closed-pipe CLI
handling. Windows SpaceMouse support is inherited; Windows hardware was not tested
for this Linux/Unraid update. The container already used the newly required Rust 1.95.

Merge conflicts were limited to Cargo.lock and generated license notices. Both the
HTTP gateway dependencies and the new MIT-licensed hidapi dependency were preserved;
license notices were regenerated. No additional package upgrades or gateway changes
were necessary. Web and MCP remain independent.

Validation used change-scoped checks; the full test suite was not rerun:

- Formatting, Clippy with warnings denied, assets, licenses and dependency layers passed.
- All ten library/web targets passed the WebAssembly compatibility check.
- 67 selected tests passed: camera (8), sketch UX (27), point alignment (6), constraint
  glyph scenarios (2), toolbar/header (3), preferences (6), CLI output (2), HTTP gateway
  (4) and stdio MCP (9).
- The Linux amd64 release image built successfully, including the independent browser app.
- Isolated HTTP MCP smoke checks passed: 14 tools, sketch/extrusion, 24000 mm3 volume,
  PNG preview, STEP download, independent sessions, authentication, origin and path rejection.
- Restarting the candidate with its test volume preserved the saved design.
- A copied public-safe design from the previous prototype loaded with 24000 mm3 volume
  and exported valid STEP. The official MCP client SDK 1.32.1 also built a 4000 mm3
  design, received a PNG preview and deleted its session successfully.
- The browser sample and active-tool highlighting were inspected visually. The CLI's
  generated 256 px icon was also inspected. Evidence and logs remain under ignored
  `target/unraid-update-4af2d06/`.

Prepared image: `solvecraft-unraid:upstream-4af2d06` (Linux amd64).
Docker image ID: `sha256:838ec8ca1705172f498404fe56086025ff3db7f225b69ccc52b6b9debee67758`.
Local archive: `target/solvecraft-unraid-upstream-4af2d06.tar` (53,562,880 bytes).
Archive SHA256: `88848d815616b621e1cecbc66a9a34c608455757d85a4ddd9f4b07bc11c540e6`.
The exported manifest was checked for the expected image tag.

The local development container was subsequently switched to this validated image,
retaining its persistent data volume and MCP token. Obsolete project build/check/candidate
containers were removed; the previous `solvecraft-unraid:prototype` image remains available
for rollback, alongside reusable build images and caches. No Unraid installation,
credential rotation, registry publication or release tag was performed. Private deployment
configuration and the local pre-replacement data backup remain ignored.

To install the prepared update, transfer and load the archive on Unraid, then change
the container's image field to `solvecraft-unraid:upstream-4af2d06` while retaining
its existing persistent data mapping, MCP token, network settings and resource limits.
Back up designs and retain the previous image before replacing the container; see
the [update workflow](../.agents/skills/update-solvecraft-unraid/references/upstream-update.md).
Nginx Proxy Manager requires no settings changes for this update.

## 2026-10-12: public registry and unofficial Community Applications packaging

The first registry build is based on source commit
`450eff4ef2fdaa47da6de8b6e9a7549d125a3989`, with the same validated upstream CAD baseline
`4af2d06`. [Container workflow run](https://github.com/denara/solidcraft-unraid/actions/runs/38180172891)
passed build, modelling/PNG/STEP, access and path/origin checks, independent sessions,
restart persistence and web assets before publication.

Image: `ghcr.io/denara/solidcraft-unraid:latest`, Linux amd64. Source-specific tag:
`ghcr.io/denara/solidcraft-unraid:sha-450eff4ef2fdaa47da6de8b6e9a7549d125a3989`.
Published digest: `sha256:279dc00e65e0ca18c27de9dce34fc53e84164443c8aced25f66c31939b381483`.
An anonymous Docker pull and anonymous registry manifest request both succeeded;
the downloaded image reports the expected source revision and architecture.

The separate public [CA repository](https://github.com/denara/unraid-templates) contains
the MIT-licensed template/metadata, a repository profile and the original attributed icon.
The CA portal validated it as public, active and MIT-licensed, then found one valid Docker
app with no hard errors or warnings and confirmed that the image is pullable.
On 2026-10-12, the owner authorized submission and acceptance of the portal terms.
The repository was submitted as **denara's Repository** and the portal confirmed
**received and auto-approved**. It states that the Docker app should appear after the
next Community Applications build publishes; feed visibility is separate from approval.

The catalog app is **SolidCraft**, explicitly an unofficial Unraid integration.
The CAD application and browser app are credited to bherbruck and the upstream SolidCraft
contributors; denara maintains only the container packaging, HTTP MCP adapter and Unraid
template. No upstream application release, version bump or release tag was created.

## 2026-10-12: upstream 07e263d (SolidCraft 0.3.2)

Advanced the deployment fork from `4af2d060073b17d3a6dcea2018ac9490740f8f4e`
to the fixed upstream snapshot `07e263d7e95cac9a6851e48bffcb79f302aabfb8`, merged
directly into the sole working branch `codex/unraid-mcp-web`. Origin's integration
branch was synchronized before integration; origin/main was already an ancestor.
The inherited upstream application version is 0.3.2; this packaging update does
not create a new application release, release branch or release tag.

Changes include removal of artificial Shell wall splits on stepped bodies, faster
cold geometry rebuilds and retained assembly geometry across selection changes,
direct Parameters access, expression completion and Enter handling, free
Shift-middle orbit, optional immediate wheel zoom, and desktop renderer/icon fixes.
The new vendored egui-wgpu is MIT OR Apache-2.0 with original license texts and
attribution. Desktop Windows hardware and OpenGL launches were not tested for
this Linux/Unraid update. No design serialization schema change was introduced.

Merge conflicts were limited to Cargo.lock and generated license notices. Both
the HTTP gateway's dependencies and upstream additions were retained; notices
were regenerated. A headless-only upstream completion-test harness initially
failed on unapplied texture deltas; it now explicitly clears them, matching the
existing UI test harness. All six completion regressions then passed with debug
checks active. No production CAD or gateway behavior was modified for that fix.

Validation was scoped to these changes, without rerunning the full test suite:

- Formatting, workspace Clippy with warnings denied, assets, license notices and
  dependency layers passed; all ten library/web targets passed WebAssembly checks.
- 118 selected tests passed: profile geometry, mesh refinement, wall regularization,
  stepped Shell/file-reference compatibility, document/engine placement caching,
  completion, viewport/navigation, preferences, theme/context menus, parameter Enter,
  CLI behavior, HTTP gateway and stdio MCP. Initial launch/filter diagnostics and
  the corrected test runs remain under ignored `target/unraid-update-07e263d/`.
- Linux amd64 release image and independent browser app built successfully.
- Isolated HTTP MCP checks passed: 14 tools, sketch/extrusion, 24000 mm3 volume,
  PNG/STEP output, independent sessions, authentication and origin/path confinement.
  Restarting the fresh candidate test volume preserved its saved public design.
- A copied 0.2.1 public fixture reopened with 24000 mm3 and exported STEP. Official
  MCP SDK 1.32.1 also built 4000 mm3, returned PNG and deleted its session.
- Browser sample and direct Parameters dialog were inspected visually at version
  0.3.2. Proof images and logs remain ignored. The generated original catalog icon
  is byte-identical to the existing icon; no template/catalog metadata changes apply.

Prepared image: `solvecraft-unraid:upstream-07e263d` (Linux amd64).
Image ID: `sha256:7f0f03fc2d399852f30e859c9ee89510119258206d901338c1ee865955f1a040`.
Archive: `target/solvecraft-unraid-upstream-07e263d.tar` (53,579,776 bytes).
Archive SHA256: `e89e1954d8d5eaf52ad91d80effee3a4c590c19d1cee703d3c90883af5356e5d`.
The exported manifest names the expected image tag.

The local development runtime `solvecraft-solvecraft-1` first ran this local image; after registry verification it was moved to the immutable public source tag below.
A private pre-update backup was preserved, along with the same persistent volume,
MCP token, loopback port/origins and security/resource limits. Health, authenticated
MCP, PNG, browser assets and read-only reopen of the public saved fixture passed.
The previous registry image is pinned as `solvecraft-unraid:rollback-450eff4`.
Obsolete owned update containers are removed only after successful checks; data
volumes, build caches/toolchain images and rollback images are retained.

Public publication is handled by the tested container workflow after the validated
source push. Registry success, exact source revision/digest and anonymous access
must be verified separately before announcing availability. Unraid and nginx/DNS
are unchanged; install a verified registry update through Unraid's normal container
update action while keeping existing settings, data and token.

Publication completed successfully in [container workflow 38217614599](https://github.com/denara/solidcraft-unraid/actions/runs/38217614599)
from tested integration commit `0dcc905c2ece6ae9eff3120be2f16f98d2aaa793`.
The workflow passed its fresh build, modelling/authentication/origin/file checks,
independent MCP sessions, PNG/STEP, restart persistence and browser assets before
publishing `latest` and `sha-0dcc905c2ece6ae9eff3120be2f16f98d2aaa793`.
Published image: `ghcr.io/denara/solidcraft-unraid:latest` (Linux amd64).
Digest: `sha256:7376ae32e4c49696c32129292ac5a8a81451085f235f93a0b8e31e2369a79344`.
Anonymous pulls of both tags succeeded with an empty Docker client configuration;
an anonymous registry manifest returned HTTP 200 and the same digest. OCI source
labels match the tested integration commit. Upstream main still matched the selected
`07e263d` snapshot at the final check.

The sole local runtime now uses the immutable public source tag, with the same
volume/token and security/resource settings; authenticated SDK modelling/PNG and
read-only public-design reopen passed again. Eight obsolete owned check/candidate
containers were removed without deleting volumes. The old 0.2.1 registry image,
local 0.3.2 archive image, build caches/toolchain images and private backups remain
available. Public template/icon blob hashes exactly match denara/unraid-templates;
no catalog commit or further CA submission was needed. To install on Unraid, use
its normal Docker container update action; this run did not install it there.

## 2026-10-12: gateway authentication and session logs

Added operational stderr events to the HTTP gateway on the validated `07e263d`
CAD baseline. This is a packaging/gateway addition, not a further upstream CAD
update or application release; application version remains 0.3.2.

Events include startup/graceful stop, accepted/rejected Bearer authentication,
origin rejection, CAD session allocation, real process-slot release, pending close,
idle expiry, full capacity, busy sessions, timeouts, subprocess/protocol failures
and rejected CAD/file requests. UTC timestamps, icons and plain `system`, `login`,
`warn`, `error` categories allow viewers to use their own palette without ANSI
escapes. The separately generated log ID is not the HTTP session credential.
Routine successful tool/browser/health requests stay quiet; operational fields
exclude raw tokens/session headers, client metadata, addresses, file paths and
model/request contents. Authentication acceptance and slot allocation are separate.

Validation: 11 gateway tests, warning-free gateway Clippy, formatting, assets,
licenses, dependency layers and ten-target WebAssembly compatibility passed.
Real isolated container checks passed for modelling/PNG/STEP, auth/origin/path
confinement, separate sessions, restart persistence and browser sample rendering.
The new `log-test.ps1` passed its four-slot allocation/release, severity/timestamp,
startup/stop, secret/header exclusion and normal-request silence checks; the
container publication workflow now runs this proof before publishing images.
Tests and evidence remain under ignored `target/unraid-logging/`.

Local image: `solvecraft-unraid:logging`, Linux amd64.
Image ID: `sha256:5db74c8c496c587e56f67113ee1a8c12244409ecef1467d3adb6c62eebde9ab2`.
Archive: `target/solidcraft-unraid-logging.tar` (53,609,472 bytes).
SHA256: `aaf2792d13e96d55c7a962aafa456d8fa36b904b8fdb93ca306c5e54587d888c`.
Registry publication and the final retained local runtime are verified separately
below. Unraid is not updated by this development task; installation uses its
normal Docker container update action, retaining existing settings/data/token.
The canonical public template and original icon have not changed.

The final logging addition also reports `token.location` on every successful startup,
not only when a token is generated. File mode names the trusted container path
(normally `/data/mcp-token`); environment mode names `SOLVECRAFT_MCP_TOKEN`, never
its value. This intentionally disclosed credential-file location is distinct from
omitted design/export paths and host volume mappings. Twelve gateway tests pass,
including repeated startup records for both modes. Fresh-container file-mode tests
confirmed two location records across restart, unchanged token and no token leakage.
The final real log proof and persisted-design reopen also passed. The superseded
initial image workflow was canceled before publication to include this addition.

Final local image: `solvecraft-unraid:logging-token-location` (Linux amd64).
Image ID: `sha256:932090de0fb756106ba2a7e89dcd766e21dfc2a3467ca092f76ab3afcd288cff`.
Archive: `target/solidcraft-unraid-logging-token-location.tar` (53,611,008 bytes).
SHA256: `d37759e8d0086137ff818c709b49b7ba45a6caf25b5041c89ed1098ba45ef4f3`.

Final publication passed [container workflow 38251162829](https://github.com/denara/solidcraft-unraid/actions/runs/38251162829)
from source commit `a3efe6fabedd3d4d6ffe032a4ac94eb43815e299`, including the new
real logging/privacy proof before publication. Public image:
`ghcr.io/denara/solidcraft-unraid:latest`, with immutable rollback/source tag
`sha-a3efe6fabedd3d4d6ffe032a4ac94eb43815e299` (Linux amd64).
Digest: `sha256:893c1260d3feb0f9ab487feb4280ee2e8c790535fc2e949651aec815a5f76723`.
Both tags pulled anonymously with an empty Docker profile; the anonymous registry
manifest returned HTTP 200 with the same digest and OCI source labels matched.

The sole local runtime `solvecraft-solvecraft-1` uses that immutable public tag.
A private pre-update backup and `solvecraft-unraid:rollback-before-logging` were
preserved. Volume, token, loopback/origin and security/resource settings are unchanged.
Health, authenticated SDK modelling/PNG, read-only public-design reopen, web assets
and actual runtime token-location/open/release logs passed without token leakage.
Seven owned obsolete check/proof/candidate containers were removed in total,
including the superseded candidate; no volumes were deleted. Build/toolchain images,
caches, prior images, archives and private backups remain. The public CA template/icon
match the canonical blobs and required no metadata push or new submission.

Later upstream movement was observed at `db0a2a0`; it was deliberately not mixed
into this gateway-only addition. The validated CAD baseline remains `07e263d`.
Unraid/nginx/DNS were not modified. Install the logging addition through Unraid's
normal container update action with the existing settings, data and token.

## 2026-10-13: upstream 913583b (SolidCraft 0.7.0)

Advanced the validated CAD snapshot from `07e263d7e95cac9a6851e48bffcb79f302aabfb8`
to the single selected upstream commit `913583bfeebb67eea406b40c9bc282bbf27726c7`
(PR #463, confirmed merged). The 191 upstream commits include native/container storage,
format 14-16 migrations and exact topology naming, new sheet/surface/text features,
geometry fixes, richer feature replies, UI/navigation and the completed SolidCraft rename.
Upstream application version 0.7.0 is inherited; this is not a new fork application release.

Integrated directly into `codex/unraid-mcp-web`, synchronized with its origin counterpart;
origin/main was already an ancestor. Conflicts in agent instructions, attribution, Cargo.lock,
shipped notices and the license roots retained both the upstream work and deployment rules.
Gateway dependency versions were retained, with no unrelated dependency upgrade. License
notices were regenerated with the HTTP server included. Original openly licensed assets
and analytic/external-tool reference fixtures retain attribution; no prohibited CAD source
was read, linked or used in the build.

Docker now builds the upstream `solidcraft-cli`/`solidcraft-web` packages and ships the
legacy `solvecraft-cli` alias. The unchanged gateway, environment variables, mounts, token,
limits and HTTP endpoint remain compatible. Font file parameters in sketch.text are confined
to the shared files directory, without environment/home expansion. Shared desktop crash
reports are blocked through both direct tools and execute/batch; their tool is omitted from
the network catalog. Requests without arguments pass through the same safety checks.
Two upstream Clippy findings were corrected without changing behavior: a solver boolean
and an HID descriptor match guard. Their selected regressions passed.

Validation used only relevant tests, not the entire suite:

- Formatting, warning-free workspace Clippy/all targets, 42 attributed assets, shipped
  licenses, dependency layers and ten-target WebAssembly compatibility passed.
- 125 selected tests passed: gateway (13), stdio MCP (13), design storage (19), document
  migrations (24), solver (10), native geometry envelope (5), XZ frames (2), naming history
  (8), preferences/legacy keys (15), CLI/catalog/legacy alias/MCP connection (11), HID parser (5).
  Five existing upstream tests in the selected MCP/storage modules remain explicitly ignored.
- Linux amd64 native CLI/server and independent WASM browser release builds passed.
- A fresh isolated four-slot candidate passed sketch/extrusion (24000 mm3), PNG/STEP,
  authentication, origin/path rejection, independent sessions and restart persistence.
  Extended smoke tests rejected shared crash/recovery access, omitted arguments and escaping
  font requests. Actual log checks passed category/timestamp/icons, capacity/release,
  secret/session-header exclusion and silence during ordinary requests.
- Official MCP SDK 1.32.1 opened copied public 0.2.1 and 0.3.2 designs (24000 mm3), exported
  STEP, saved/reopened the new container format, built/rendered 4000 mm3 and deleted its
  session. Uploaded confined Liberation Sans text extruded successfully (27.1114 mm3).
- The actual browser sample visibly rendered at 0.7.0, independently of MCP models. The
  compatibility CLI alias reported 0.7.0. Evidence stays in ignored target/unraid-update-913583b.

Image: `solvecraft-unraid:upstream-913583b` (Linux amd64).
Image ID: `sha256:660d743da7fe150aded0b80301395c5d8008741ab64e3fc46532ca786a209305`.
Archive: `target/solidcraft-unraid-upstream-913583b.tar` (85,583,872 bytes).
SHA256: `b0ebf645b25a55a3c56dada2c717919608d493e2873f0c897caa596abbe67b11`.
The export manifest names the expected image tag.

Publication and local runtime replacement are verified separately below. The canonical
Unraid template/icon have not changed. Existing files remain readable, but designs saved
with the new SolidCraft format/container are not readable by old application builds.
Retain a data backup for rollback; browser storage is separate from the server volume.
No Unraid/nginx/DNS installation or application release/version bump/tag is performed.

Publication completed in [container workflow 38363021056](https://github.com/denara/solidcraft-unraid/actions/runs/38363021056)
from validated merge commit `54213307c09db2352865118952a2cdad79be9a08`. Its fresh image
passed modelling/PNG/STEP, authentication/origin/file and extended font/diagnostic confinement,
independent sessions, restart persistence, browser assets and actual logging/privacy before
publication. Public image: `ghcr.io/denara/solidcraft-unraid:latest`; immutable source tag:
`sha-54213307c09db2352865118952a2cdad79be9a08` (Linux amd64).
Digest: `sha256:b8df1550b94b547373bd6b983a7f23816da506057abd0260340a88c3a6fa8732`.
Both tags pulled anonymously with a fresh empty Docker configuration. An anonymous manifest
returned HTTP 200 and the same digest; OCI source/architecture matched the validated commit.

The sole remaining local runtime `solvecraft-solvecraft-1` now uses that immutable public
source tag and is healthy at 0.7.0. Private data/configuration backup and the previous image
`solvecraft-unraid:rollback-before-913583b` were retained. Persistent volume, MCP token,
ports/origins and security/resource limits are unchanged. Authenticated SDK modelling/PNG,
read-only public saved-design reopen, actual browser rendering and file-token-location plus
session open/release logs passed after replacement. Seven obsolete owned build/check/candidate
containers were removed after inspecting labels, workspace mounts, images and inactivity;
no volumes were deleted. Reusable toolchain/build caches, prior images, archives and private
backups remain. CA template and original icon blobs match their public repository exactly;
no catalog commit or new submission was needed. Install through Unraid's normal SolidCraft
container update action, preserving settings/data/token and a pre-update design backup.
This run did not modify Unraid or nginx/DNS.

Upstream main still matched the selected 913583b snapshot at the final verification.

## 2026-10-13: upstream be55a49 (SolidCraft 0.8.0, format 17)

Advanced the validated snapshot from `913583bfeebb67eea406b40c9bc282bbf27726c7`
to the fixed upstream commit `be55a49b047eb516c88a1f8add5723818cd2b57d` (PR #728,
confirmed merged). The 94 new commits include linked design components, compact MCP
execute/batch replies, named-view/camera screenshots, portable thumbnails, materials and
visibility, exact geometry and fillet improvements, new sketch windows, and format 17.
The inherited application version is 0.8.0; the selected main snapshot includes later
changes beyond the initial 0.8.0 release, which only knows format 16. No fork application
release, version bump or tag is created.

Merged directly into `codex/unraid-mcp-web` after synchronization; origin/main was an
ancestor. Only the generated third-party notices conflicted and were regenerated with
the gateway license roots retained. The upstream quick-xml 0.41.0 security update and
original/attributed assets were retained. Gateway dependency versions remain unchanged.
Toolchain, CLI compatibility alias, web/HTTP endpoints and container settings are retained.

New linked components require confinement on both insert and refresh: the HTTP adapter
resolves component.insert_design file parameters, and each CAD subprocess receives a link
root. Engine reads revalidate resolved stored links against that root, rejecting parent
escape and symlinks even for uploaded documents and later component.update_links calls.
Desktop link behavior is unchanged when no network root is supplied. Regression tests
cover allowed normalized paths and outside/symlink rejection. The public workflow's smoke
proof now inserts/refreshes an allowed link and rejects a tampered stored link before it
can read outside the files directory. Existing font/recovery/diagnostic protections remain.

Validation was scoped to the changes; the entire suite was not rerun:

- Formatting, warning-free workspace Clippy/all targets, 43 attributed assets, license
  notices, dependency layers and ten-target WebAssembly compatibility passed.
- 128 selected tests passed: gateway 13, MCP 23, design storage/thumbnail 20, format
  migrations 24, linked components/confinement 4, rendering backend/request safety 9,
  named views 2, Sketch Scale UI 6, CLI/alias/catalog/connectivity 11, variable/taper/spline
  fillets 6, Sketch Offset UI 2, SVG/3MF parser checks 7, and one Boolean determinism test (six rebuilds). Two
  existing storage benchmarks remain ignored. Initial lock-version and filter diagnostics
  remain under ignored target/unraid-update-be55a49 alongside final passing results.
- Linux amd64 native/server and independent WASM browser release builds passed.
- A fresh isolated candidate passed modelling (24000 mm3), PNG/STEP, auth/origin/file
  confinement, independent sessions, persisted-design reopen after restart and real log
  capacity/release/privacy/noise checks. Tampered stored links were rejected, while allowed
  links inserted and refreshed with unchanged volume. File/font/diagnostic probes passed.
- Official MCP SDK 1.32.1 reopened copied public 0.2.1, 0.3.2 and 0.7.0/format-16 fixtures,
  measured 24000 mm3, exported STEP and saved/reopened the new format. It built/rendered
  4000 mm3, used an uploaded confined font, verified compact execute output and a named
  camera PNG, then refreshed a saved linked part from 6000 to 9000 mm3 and deleted its
  session. The actual independent browser sample visibly rendered at 0.8.0.

Image: `solvecraft-unraid:upstream-be55a49` (Linux amd64).
Image ID: `sha256:ab32131fda537570cf78e8b9f0b05812eaf537063b894a88c86669af7cc61d74`.
Archive: `target/solidcraft-unraid-upstream-be55a49.tar` (87,734,272 bytes).
SHA256: `5509887173d9877a12843001827eb84a83a3276b111618e55f9cc416dae635db`.
The export manifest was checked for the expected tag. Existing saved designs remain
readable; newly saved format-17 designs require this snapshot or a newer one, so retain
pre-update server and separate browser-design backups for rollback.

Publication and final local runtime/cleanup are verified separately below. The canonical
CA template and original icon are unchanged. Unraid/nginx/DNS are not modified. The active
daily automation remains scheduled for 09:00 Europe/Berlin. Later upstream movement at
`a8b3b21fd0ec09f5c5353df16cfbd441158720d6` (left-side feature history) was observed before
publication; it is intentionally left for the next fixed-snapshot update.

Publication passed [container workflow 38437831894](https://github.com/denara/solidcraft-unraid/actions/runs/38437831894)
from validated merge commit `054e751c6a09d9ba571bddcbe0dabbe930069e6e`. The fresh build
passed modelling/PNG/STEP, authentication/origin/file/font/diagnostic and stored-link
confinement, independent sessions, restart persistence, browser assets and operational
logging/privacy checks before publishing the immutable source tag and latest.
Public image: `ghcr.io/denara/solidcraft-unraid:latest` (Linux amd64), immutable tag
`sha-054e751c6a09d9ba571bddcbe0dabbe930069e6e`.
Digest: `sha256:8ae80566da970fcaeed941e0a24ff72c6f721ce7d5c5f14f72fda7f6ee0a87cd`.
Both tags pulled anonymously with a fresh empty Docker configuration; the anonymous
manifest returned HTTP 200 with the same digest and matching OCI source/architecture.

The sole local runtime `solvecraft-solvecraft-1` now runs that public immutable image,
healthy at 0.8.0. A private pre-update data/config backup and rollback image
`solvecraft-unraid:rollback-before-be55a49` (previous public 0.7.0) were preserved.
Volume, token, ports/origins and security/resource limits are unchanged. Authenticated
SDK modelling/PNG and read-only known public saved-design reopen passed after replacement;
the actual browser canvas rendered at 0.8.0 and startup/token-location/session logs passed.
Six owned obsolete check/supplement/candidate containers were removed only after verifying
labels, images, workspace mounts and inactivity. No volumes were deleted. Toolchain images,
Cargo/build caches, archives, earlier images and private backups remain. Public template
and icon blob hashes match exactly, so no CA metadata commit or new submission was needed.

On Unraid, back up server designs and separately export browser designs before updating
SolidCraft through its normal Docker update action; retain existing settings/data/token.
Reload the browser afterward. Format 17 requires this main snapshot or a newer one, including
for rollback between builds that display the same 0.8.0 version. Unraid/nginx/DNS remain
unchanged by this development task; the daily 09:00 Europe/Berlin automation remains active.

The final upstream check observed 16766bdbc79a4b9ec46bb8b9879587f38ce2994d; later movement is deferred to the next fixed-snapshot update.

## 2026-10-14: upstream 8ea1fd64 (SolidCraft 0.10.0, format 20)

Advanced from `be55a49b047eb516c88a1f8add5723818cd2b57d` to the fixed
`8ea1fd643fb70cb17f8e335c57de23f03a3415a4` snapshot (PR #1043, confirmed merged),
merging directly into `codex/unraid-mcp-web`. The 159 non-merge upstream commits include
thin extrusions, surface modelling, material cards, GPU/display improvements, replay-script
export, more localization and the independent browser's offline/update support.
The inherited version is 0.10.0; no application release, version bump or release tag is created.
Origin/main was an ancestor and the deployment branch matched its remote before integration.

Resolved conflicts in Cargo.lock, attribution and generated license notices, preserving
HTTP dependencies and all original/openly licensed assets. Regenerated notices retain the
server license roots. The HTTP worker explicitly allows its files root under upstream's new
native MCP path scope. A new --quiet option suppresses informational scope paths while retaining
protocol output and confinement; a CLI regression test proves both. Existing token, font,
stored-link, diagnostics, origin, session and logging protections remain active.

The native container integration retains forbid(unsafe_code) and omits the new macOS-only
unsafe Finder event bridge; normal command-line file opening and Linux behavior are retained.
Upstream's JavaScript service worker is browser infrastructure, independent of HTTP MCP.
Three small Clippy corrections preserve the affected finite geometry and corner predicates;
the sheet correction is test-only. A test-only enum parser normalizes Windows CRLF before
checking golden feature/reference fixtures; its two failures were not CAD behavior failures.

Validation is scoped, without rerunning the complete test suite:

- Formatting, workspace/all-target Clippy with warnings denied, attribution/assets, licenses,
  layers and all eleven WebAssembly targets passed. The upstream wasm-only preview enum
  still emits one harmless dead-code warning; native Clippy is clean.
- 176 selected tests passed: gateway 13, stdio MCP 35, VFS confinement 8, design archives 20,
  format migrations 27, renderer backend 9, GPU module 5, offline generator 6, CLI 10,
  mesh-grid 4, linked designs 4, sheet regression 1, thin-extrude UI 3, reference walks 4,
  sketch corners 13, material cards 8 and thin-extrude engine 6. GPU comparisons permit
  adapter-unavailable skips; no physical GPU certification is claimed. Three existing
  benchmarks remain ignored. Initial diagnostic logs and corrected test filters remain local.
- Fresh isolated candidate passed 24000 mm3 modelling, PNG/STEP, authentication, origin,
  path/font/diagnostic/stored-link confinement, independent sessions, restart persistence,
  capacity/release/noise/privacy logs and the compatibility CLI alias.
- Official SDK 1.32.1 reopened copied public 0.2.1, 0.3.2, 0.7.0/format16 and 0.8.0/format17
  files at 24000 mm3, exported STEP, and saved/reopened format20. It rendered 4000 mm3,
  used a confined uploaded font, checked compact output and named camera rendering, refreshed
  a linked part from 6000 to 9000 mm3 and built/rendered a 2400 mm3 thin wall.
- The actual browser independently rendered Sample Plate at 0.10.0. Root-absolute asset URLs
  prevented the copied container site from starting in the upstream subpath test harness;
  packaging now uses relative URLs, as upstream's default does. Final native CLI/server
  SHA256 hashes are unchanged by this web fix; saved-design reopen passed on the final image.
- Chromium with software graphics tested the final built site through all 19 offline/update
  scenarios (21 launches): offline/slow start, subpath isolation, broken/overlapping downloads,
  hash consistency, tab retirement, removed deployments and development worker retirement.
  Offline caches contain only generated public web assets, never MCP or saved server designs.
  The publishing workflow now verifies sw.js/build.json and tracks build-generator changes.

Image: `solvecraft-unraid:upstream-8ea1fd64` (Linux amd64).
Image ID: `sha256:461654a1a71877ce1e742f60f2a889df8d2203b66433e3cf3af420c30d065ede`.
Archive: `target/solidcraft-unraid-upstream-8ea1fd64.tar` (93,068,800 bytes).
SHA256: `33aed40bd5dfd5002432e419bec6af1472bd8cade91febb6aa188fad277ddefc`.
Export manifest and expected tag were checked. Evidence remains under ignored
`target/unraid-update-8ea1fd64/`, including the native thin-wall PNG.

Public image publication and local runtime replacement/cleanup are verified separately below.
The canonical CA template and original icon hashes match the public repository exactly, so
no catalog commit or submission is needed. No Unraid/nginx/DNS changes are made. Before an
Unraid update, back up server designs and separately export browser designs; format20 saves
need this snapshot or newer for reading, including rollback. The daily 09:00 automation remains.
Later upstream main moved to `54a8c807bf205a12b1c15d896e8325c2adfd2ae6`; its libraries and sheet
perforations are deferred to the next fixed-snapshot run.

Publication passed [container workflow 38601814806](https://github.com/denara/solidcraft-unraid/actions/runs/38601814806)
from validated merge `a28c4d5f70593b034e5956e042157260fa85e236`. The public build repeated
modelling/PNG/STEP, auth/origin/file/font/diagnostic/stored-link confinement, independent
sessions, restart persistence, browser/offline assets and logging/privacy proofs before push.
Public image: `ghcr.io/denara/solidcraft-unraid:latest` (Linux amd64), immutable tag
`sha-a28c4d5f70593b034e5956e042157260fa85e236`.
Digest: `sha256:7b8a1790e3b45388d95ce67485404c5c96a671c01c45c9a3c57ab0dbb121f6e2`.
Both tags pulled anonymously with an empty Docker configuration; the anonymous manifest
returned HTTP 200 with matching digest, OCI source and architecture.

The sole local runtime `solvecraft-solvecraft-1` now runs that immutable public image,
healthy at 0.10.0. A private data/config backup and rollback image
`solvecraft-unraid:rollback-before-8ea1fd64` (previous public 0.8.0) remain available.
Volume, MCP token, full environment, user, ports/origins and resource/security limits are
preserved. Authenticated SDK modelling/PNG and read-only known public saved-design reopen
passed; the actual browser visibly rendered Sample Plate at 0.10.0 after replacement.
Thirteen owned obsolete build/check/offline/fixture/candidate containers were removed after
label, image, mount and activity checks. Diagnostics remain local; no volumes were deleted.
Reusable toolchain/browser images, build caches, archives and private backups remain intact.
No CA metadata commit was required and no Unraid installation or nginx/DNS change was made.

Before updating through Unraid's normal Docker action, back up server and separate browser
designs, retain the existing token/settings/data mapping and reload the browser afterward.
New format20 designs require this snapshot or newer. The final upstream check observed
`805ea45be6db658061cb44d13fcc4d532bb04f5e`; later changes are left to the next fixed-snapshot run.

## 2026-10-15: upstream b3df2c38 (SolidCraft 0.11.0, format 21)

Advanced the validated and publicly distributed baseline from
`8ea1fd643fb70cb17f8e335c57de23f03a3415a4` to the single fixed snapshot
`b3df2c382b5cc600e42273ed6c21466bab181a71` (PR #1313, confirmed merged).
The 100 non-merge upstream commits add headless CPU render jobs, screenshot cameras and
optional grid/axes, local material/appearance libraries, model metadata, improved joints,
sheet conversion/perforations, sketch patterns, asynchronous UI evaluation and original
rendering work. The inherited main-branch application version is 0.11.0 and design format 21;
this integration does not create an application release or release tag.

The branch was clean and synchronized with origin/codex/unraid-mcp-web; origin/main was
an ancestor. Merged directly into the sole deployment branch. Conflicts were resolved in
AGENTS.md, CLAUDE.md, ATTRIBUTION.md, native main and kernel coplanar handling. Kept strict
fork privacy/unsafe rules, all original asset attribution and the upstream GrownBoss union
branch. Removed a duplicated historical icon row from the vendored-source table while
retaining its canonical original-asset attribution. Gateway dependencies and compatibility
names are preserved; the workspace lock advances the server's inherited version only.
Generated license notices remain current and include the HTTP adapter.

The Linux container fork also omits the new Windows-only unsafe native exception bridge,
as it already omits the macOS Finder bridge; Rust crash/recovery and safe startup handling
remain present. No unsafe exception is introduced. Three behavior-preserving lint adjustments
make new pattern validation, seam predicates and the generic Option/Vec/array walks compile
under warning-denied checks. Golden expression/reference/geometry and targeted regression
checks cover the walks and the resolved geometric behavior.

Validation was change-scoped; the complete test suite was not rerun:

- Formatting and warning-denied workspace/all-target Clippy passed, alongside all 87
  attributed assets, dependency layering (16 crates), license notices and eleven-target
  WebAssembly compatibility. The wasm build reports an unused scope field in upstream's
  off-thread UI request; native Clippy is clean. The new proc-macro crate also builds/tests;
  it declares no standalone unit tests and is exercised by document golden fixtures.
- 247 selected tests passed: 191 in the main MCP/VFS/archive/format/catalog/reference-walk,
  render admission/job/texture, library/link and CLI checks; 40 joint, periodic seam and
  asynchronous UI regressions; 16 direct path/font, sketch-pattern, watertight primitive and
  coplanar/Boss-union tests. Two existing archive benchmarks remain ignored. Initial lint
  diagnostics and corrected zero-match filters are preserved privately under target.
- The release Linux amd64 container and independent WASM app built. A fresh test volume,
  loopback port and disposable credential passed 24000 mm3 sketch/extrusion, PNG/STEP,
  auth/origin/file/font/diagnostic/stored-link confinement, independent sessions, restart
  reopen, compatibility alias and logging capacity/release/noise/privacy proofs.
- Official MCP SDK 1.32.1 reopened copied public 0.2.1, 0.3.2, 0.7.0/format16,
  0.8.0/format17 and 0.10.0/format20 files at 24000 mm3, exported STEP and roundtripped
  the current native design. It also rendered 4000 mm3, used a confined uploaded font,
  checked compact replies and a named camera, refreshed a link from 6000 to 9000 mm3,
  and rendered a 2400 mm3 thin wall.
- New behavior was exercised on that actual image: a guides-free native screenshot,
  library export/inspect with forbidden outside paths, CPU render.start/status/export to
  a valid PNG, and rejection of another session's render-job identity. No real saved file
  or token was used for these probes. Native proof PNGs were inspected.
- The actual browser independently rendered Sample Plate at 0.11.0. Chromium with software
  graphics ran the built site through all 19 offline/update scenarios (21 launches),
  including failed/overlapping downloads, tab retirement, subpath isolation and offline
  startup. No physical GPU, Windows hardware or native macOS behavior is certified here.

Image: `solvecraft-unraid:upstream-b3df2c38` (Linux amd64).
Image ID: `sha256:a3cd06061800ee47caae8b6f9f2b5d49cfa9182a076a111de09234617a362723`.
Archive: `target/solidcraft-unraid-upstream-b3df2c38.tar` (97,716,224 bytes).
SHA256: `239eaf0630ee9e359bb0e5e32023d524772441e5b9e6afdce36f940a0c1e8518`.
The export manifest has the expected tag. Logs and public-safe visual evidence stay in
ignored target/unraid-update-b3df2c38, outside Git and the container build context.

Registry publication and the authorized local replacement/cleanup are verified separately
below. The canonical CA template and original icon hashes still match the public catalog
repository; no metadata commit or new submission is needed. No Unraid/nginx/DNS changes
are made. Keep server and separate browser-design backups before updating: format21 saves
need this snapshot or a newer build, including during rollback. Upstream main still matched
the selected b3df2c38 snapshot at the pre-publication fetch.

Publication passed [container workflow 38698443874](https://github.com/denara/solidcraft-unraid/actions/runs/38698443874)
from validated integration commit `123d041b368826c7e932ddf82274c2379f0e9f4b`. The fresh
public build repeated modelling/PNG/STEP, independent sessions, authentication/origin and
file/font/diagnostic/stored-link confinement, persisted reopen after restart, browser assets
and operational logging/privacy checks before publishing latest and the immutable source tag.
Public image: `ghcr.io/denara/solidcraft-unraid:latest` (Linux amd64), immutable tag
`sha-123d041b368826c7e932ddf82274c2379f0e9f4b`.
Digest: `sha256:b1797a37108330b0402a15b279b192eabf2bfffeb2fbf26e9fd56520a06c74a2`.
Both tags pulled anonymously using an empty Docker configuration; an anonymous manifest
request returned HTTP 200 with matching digest, source label and architecture.

The sole remaining local runtime `solvecraft-solvecraft-1` now runs that immutable public
image, healthy at 0.11.0. Private pre-replacement data/config backups and the prior public
0.10.0 image `solvecraft-unraid:rollback-before-b3df2c38` remain available. Volume, token,
full environment, user, ports/origins and security/resource settings are unchanged.
Authenticated SDK modelling/PNG and read-only known public saved-design reopen at 24000 mm3
passed after replacement; the actual independent browser rendered Sample Plate at 0.11.0.
Eight owned obsolete check, supplement, fixture, security, offline and candidate containers
were removed only after inspecting labels, images, workspace mounts and activity. No volumes
were deleted. Diagnostic logs, reusable toolchain/browser images, Cargo/build caches,
archives, old compatibility fixtures and private backups remain intact.

No CA metadata commit or new submission was needed. Unraid/nginx/DNS were not changed.
On Unraid, back up server designs and separately export browser designs, update the existing
container through the normal Docker action with the same settings/data/token, then reload
the browser. Newly saved format21 documents require this snapshot or newer for reopening.
The final upstream fetch observed `6f115ad7409af91716fe52b41bea6e6bacffcece`; subsequent
upstream movement is deferred to the next fixed-snapshot run.

## 2026-10-16: upstream 3707a67c (SolidCraft 0.13.1 development snapshot, format 25)

Advanced the validated baseline from `b3df2c382b5cc600e42273ed6c21466bab181a71`
to the single fixed upstream snapshot `3707a67cee8ff9da897d9a9b9b5174739a0d4ee2`.
Its 145 non-merge commits include typed feature-field roles (PR #1273, confirmed merged),
Motion Trace, mesh collision, sketch-line Split Body, revised surface/sheet/tessellation
operations, shared GPU/CPU capture, glTF imports, and open FreeCAD/Rhino file imports.
The package reports 0.13.1; main already carries five pending design-format changes and
writes format 25. This is a tested development snapshot, not an application release.

Started with a clean, synchronized codex/unraid-mcp-web; origin/main was an ancestor.
Merged directly into that sole branch, preserving published history. Resolved conflicts
in instructions, Cargo.lock, generated notices, desktop lint/startup declarations, pattern
validation and corner selection. Retained new direction validation and construction-side
selection. The new Windows unsafe resize bridge is omitted alongside the existing Finder
and Windows native-crash bridges; safe egui resizing and Linux/container behavior remain.
Two equivalent boolean simplifications satisfy warning-denied Clippy without relaxing it.
The fork retains strict shipped-license freshness and the HTTP server license/layer roots.
Cargo.lock adds the adapter graph to the selected upstream lock without unrelated upgrades.

Validation was scoped to changed behavior and deployment boundaries, not the entire suite:

- 312 selected tests passed: 243 HTTP gateway, stdio MCP, scoped VFS, archive, glTF/native
  import, format/golden walk, direct path/font, capture, file/link, sketch pattern/corner
  and CLI tests; 69 general surface-fill, adapter-policy, joints/Motion Trace, coplanar
  and sketch-line Split Body checks. Five existing tests/benchmarks remain ignored.
- Formatting, workspace/all-target Clippy with -D warnings, 90 attributed assets, dependency
  layering (16 crates), regenerated notices and eleven-crate WebAssembly checks passed.
  cadmpeg's Apache-2.0 open-format codecs only (fcstd/rhino/step) are enabled; commercial
  formats and sat are disabled. No prohibited CAD code was read, linked or copied.
- Built the release Linux amd64 container and independent WASM app. A new test volume,
  loopback port and disposable token passed HTTP MCP sketch/extrusion at 24000 mm3,
  PNG/STEP, independent sessions, auth/origin/file/font/diagnostic/stored-link rejection,
  persisted reopen after restart, and operational logging/capacity/release/privacy/noise.
- Official MCP SDK 1.32.1 reopened public 0.2.1/0.3.2 and format16/17/20/21 files at
  24000 mm3, exported STEP and saved/reopened the current format. The actual ZIP contains
  document.json stamped solidcraft/25 and the five pending change names. Verified uploaded
  font geometry, compact replies/named cameras, a saved link changing 6000 to 9000 mm3,
  a 2400 mm3 thin wall, confined library paths, completed PNG render jobs and job isolation.
- New imports were exercised through real HTTP MCP: public FCStd/3dm boxes each measure
  6000 mm3; our analytic tetrahedron loads from glTF with a relative external buffer.
  Parent traversal, encoded traversal, absolute paths and network buffer URIs are rejected.
  Sketch-line Split Body yields 2400/3600 mm3 from a 6000 mm3 box. Screenshot metadata
  explicitly reports the container's CPU fallback and its limitation warning.
- The actual browser independently rendered Sample Plate at 0.13.1; native proof PNGs were
  visually inspected. Chromium software graphics passed every built-site offline/update
  scenario (19 scenarios, 21 launches). No physical GPU, Windows or macOS certification.
  An initial new SDK upload assertion expected 200 instead of the valid 201 response;
  corrected the harness and repeated the affected SDK checks successfully.

Image: `solvecraft-unraid:upstream-3707a67c` (Linux amd64).
Local image ID: `sha256:4c3930dc445b2b7f1004105045de5ff5c395c9b09487f72a8fc5f5a2b21853eb`.
Archive: `target/solidcraft-unraid-upstream-3707a67c.tar` (142,574,080 bytes).
SHA256: `7a7ed1eec37013167bfb4c819db867e9c866e50018e7db41bf66b7b51823b432`.
Exported manifest names the expected image tag. Private diagnostics and public proof models
remain under ignored target/unraid-update-3707a67c, excluded from Git and build context.
The canonical CA template and original icon still match denara/unraid-templates; no catalog
commit or portal action is required. Publication/local replacement evidence follows below. No Unraid installation or nginx/DNS change is performed.

Before updating Unraid, back up server files and separately export browser designs; preserve
the existing token, data mapping and settings. Reload the browser after the container update.
Format25 saves require this snapshot or a compatible newer build; the released 0.13.1 and
older images must not be assumed to reopen them. Keep pre-update copies for rollback.
Publication passed [container workflow 38867713254](https://github.com/denara/solidcraft-unraid/actions/runs/38867713254)
from validated source/merge commit `8e0bc62b0c6ce3284506df38ae0d9ce5297ac1a7` on
codex/unraid-mcp-web. The fresh CI image passed modelling, PNG/STEP, independent sessions,
auth/origin/file/font/diagnostic/stored-link checks, persisted reopen after restart, browser
assets and operational logging/privacy checks before pushing the immutable source tag and latest.
Public image: `ghcr.io/denara/solidcraft-unraid:latest`, immutable tag
`sha-8e0bc62b0c6ce3284506df38ae0d9ce5297ac1a7` (Linux amd64).
Digest: `sha256:d3fcdf5a53afe75995da524ce6eaf494e0619d1e94017fa83bb933624e89aa6e`.
Both tags pulled anonymously through an empty Docker configuration, and an anonymous
manifest request returned HTTP 200 with matching digest, OCI source revision and architecture.

The sole remaining local runtime `solvecraft-solvecraft-1` runs that immutable public image,
healthy at 0.13.1. A private pre-replacement data/config backup and the previous public
0.11.0 image `solvecraft-unraid:rollback-before-3707a67c` remain available. The same data
volume, token, complete environment, user, ports/origins and security/resource limits were
verified after replacement. Authenticated SDK modelling/PNG and read-only reopening of the
known public saved example at 24000 mm3 passed without saving over existing data. The actual
independent browser visibly rendered Sample Plate at 0.13.1 after replacement.
Five owned obsolete check, fixture, offline, supplement and candidate containers were removed
only after label, image, workspace/volume mount and activity inspection. No volumes were deleted.
Diagnostics, reusable toolchain/browser images, Cargo/build caches, private backups and the
previous image remain available. No CA metadata commit, Unraid installation or nginx/DNS
change was needed. On Unraid, back up server designs and separately export browser designs,
update the existing container with unchanged settings/data/token, and reload the browser.
Format25 designs require this snapshot or a compatible newer build for reopening.
The final upstream fetch observed `db1fd39139596ecfcce0c27dfcc9fa33d1c45e5b`; changes after the fixed target
are deferred to the next update run.

## 2026-10-17: upstream c5992386 (SolidCraft 0.14.0 development snapshot, format 26)

Advanced the validated baseline from `3707a67cee8ff9da897d9a9b9b5174739a0d4ee2`
to the single fixed snapshot `c59923865324cb487ff90def4361ad9c7d8a2556`
(PR #1827 confirmed merged). Its 91 non-merge commits add cam couplings, motion plots,
interference analysis and GIF/PNG animation export, Class-A surface work, feature-pattern
alignment, expression-driven hole positions, shared navigation controls, viewport depth fixes,
Linux spacenavd support and a corrected SVG picker filter. Upstream's package version is
0.14.0; main has three pending changes beyond the folded format25 and writes format26.
This is container packaging of a tested main snapshot, not an application release or tag.

Started clean and synchronized with origin/codex/unraid-mcp-web; origin/main was an ancestor.
Merged directly into that sole branch without conflicts, preserving published merge history,
HTTP MCP/browser independence, strict unsafe/privacy rules and the omitted native bridges.
Three equivalent boolean simplifications (curve-blend length validation and two feature
pattern/mirror Option predicates) satisfy warning-denied Clippy; no warning was suppressed.
The first local build was cancelled and rebuilt with those final corrections. Diagnostics
remain private. Cargo.lock changes the gateway's inherited version only beyond upstream's
graph; weezl's MIT/Apache-2.0 LZW code was already an indirect dependency. Regenerated notices
and server license/layer roots remain correct. The canonical CA template/icon hashes match
denara/unraid-templates; no catalog commit or portal submission is needed.

Validation was scoped to the changes and deployment boundaries, not the complete test suite:

- 382 selected tests passed: 329 gateway/stdio MCP, VFS/archive, format/golden walks,
  direct file/font scoping, motion/analysis/animation/cam/joints, file commands, GIF,
  navigation, CLI and curve-blend checks; 53 feature-mirror/pattern, file-picker,
  expression-driven hole and surface command regressions. Five existing tests/benchmarks
  remain ignored. The analytic rounded-corner rolling-ball case passed in the selected
  31-case blend group; it is a longer check, not a timeout or ignored failure.
- Formatting, workspace/all-target Clippy with -D warnings, all 95 attributed assets,
  dependency layering (16 crates), fresh license notices and eleven-crate Wasm checks passed.
  The Linux amd64 release CLI/gateway and independent browser app built successfully.
- A new named test volume, loopback port and disposable token passed real HTTP MCP
  sketch/extrusion at 24000 mm3, PNG/STEP, independent sessions, auth/origin and
  file/font/diagnostic/stored-link confinement, restart reopen, compatibility CLI alias,
  logging severity/icons, authentication/session capacity/release and no secret/noise leakage.
- Official MCP SDK 1.32.1 reopened copied public 0.2.1/0.3.2 and format16/17/20/21 designs,
  plus the previous snapshot's format25 with its five pending names, at 24000 mm3.
  Save/reopen produced an actual ZIP document.json stamped solidcraft/26 with cam-couplings,
  fillet-corner-and-loft-continuity and hole-position-expressions. STEP, uploaded-font
  geometry, compact/named-camera replies, linked-file refresh (6000 to 9000 mm3), thin
  extrusion (2400 mm3), render-job PNG export and cross-session job rejection also passed.
  Existing public FCStd/3dm/glTF imports and their external buffer path guards still passed.
- New behavior passed on that actual image through HTTP MCP: explicit window screenshots
  correctly error in the headless service; model pictures remain available. A slider study
  reports the analytic -5 mm/s velocity and detects intentional overlap. An exported GIF
  has three real 64x40 frames; three PNG frames render different start/end placements.
  Out-of-workspace GIF/folder destinations are refused and joint values stay unchanged.
  Native start/end PNGs were visually inspected, without using or overwriting real designs.
- The actual independent browser rendered Sample Plate at 0.14.0. Chromium software
  graphics passed all 19 built-site offline/update scenarios (21 launches). Physical GPU,
  Windows/macOS platform bridges and a real SpaceMouse are outside this container proof.

Image: `solvecraft-unraid:upstream-c5992386` (Linux amd64).
Local image ID: `sha256:9e98221b1506044025660b77a9fcc92cf03969a61eb13c19a5c1531f91eceaa5`.
Archive: `target/solidcraft-unraid-upstream-c5992386.tar` (144,539,136 bytes).
SHA256: `dd46b82831c059dec4045d2825398b1c6b24c638064d60c8d22b8883ceb0f3eb`.
The export manifest names the tested tag. Proof models, PNG/GIF files, logs and private
configuration stay under ignored target/unraid-update-c5992386, excluded from Git/build context.
Verified registry publication and local replacement/cleanup are recorded separately below.
No Unraid installation, nginx/DNS change or application release is performed.

Before updating Unraid, back up server files and separately export browser designs. Preserve
the existing token, data mapping and settings, then reload the browser. Format26 saves need
this snapshot or a compatible newer build; upstream's released 0.14.0 reads up to format25.
Retain pre-update design copies and the previous image for rollback.

Publication passed [container workflow 39013719874](https://github.com/denara/solidcraft-unraid/actions/runs/39013719874)
from validated integration/source commit `8d476cedf3b90671a4ca347a5f3d168b6d5651ad`
on codex/unraid-mcp-web. The fresh CI image passed modelling/PNG/STEP, independent sessions,
auth/origin/file/font/diagnostic/stored-link confinement, persisted reopen after restart,
browser assets and operational logging/privacy checks before registry publication.
Public image: `ghcr.io/denara/solidcraft-unraid:latest`, immutable tag
`sha-8d476cedf3b90671a4ca347a5f3d168b6d5651ad` (Linux amd64).
Digest: `sha256:05b66b15a73a33be6fcbb970281ca24d98d2f4f937b8ae8976787a320bc71a7b`.
Both tags pulled anonymously using an empty Docker configuration. An anonymous registry
manifest request returned HTTP 200 and matched the digest, OCI source revision and architecture.

The sole remaining local runtime `solvecraft-solvecraft-1` runs that immutable public image,
healthy at 0.14.0. Its private pre-replacement data/config backup and previous public 0.13.1
image `solvecraft-unraid:rollback-before-c5992386` remain available. The data volume, MCP token,
complete environment, user, ports/origins and all resource/security settings were preserved.
Authenticated SDK modelling/PNG and read-only reopen of the known public saved example at
24000 mm3 passed after replacement without saving over existing designs. The actual browser
independently rendered Sample Plate at 0.14.0 after replacement.
Five owned obsolete checks, fixture, offline, supplement and candidate containers were removed
only after inspecting fresh labels, images, mounts and activity. No volumes were deleted.
Diagnostics, reusable toolchain/browser images, Cargo/build caches, private backups, compatibility
fixtures, archives and rollback images remain. No CA metadata commit, portal action, Unraid
installation or nginx/DNS change was required. On Unraid, back up server files and separately
export browser designs, update the existing container with the same settings/data/token and
reload the browser. Newly saved format26 documents need this snapshot or a compatible newer build.

The final upstream fetch observed `c59923865324cb487ff90def4361ad9c7d8a2556`. The selected target was still current.

## 2026-10-17 — Protected file and session workspace

Implemented the approved dashboard on `codex/unraid-mcp-web`, published from source
`51b53cf9c562e14ae3fad5598631be1b5fc09241`. This deployment feature keeps the validated
CAD baseline `c59923865324cb487ff90def4361ad9c7d8a2556`, version 0.14.0 and format26.
It also publishes the preceding Unraid category-color correction `dfbaf6ed`.
The final upstream check observed `6bde126a` (grid-union regression seed, #1813);
those newer CAD changes are separate from this feature and were not integrated here.
Origin's integration branch was synchronized; origin/main remained an ancestor.

`/workspace` now provides the approved dark file/session overview, search, filters and
authenticated downloads. It distinguishes opened files, in-flight requests, confirmed
unsaved changes and new unsaved models. The existing MCP token grants a bounded browser
session through an HttpOnly, SameSite=Strict cookie, with Origin/Host and CSRF checks;
the cookie does not authenticate `/mcp` or the Bearer file API. Browser CAD stays independent.
The gateway adds `workspace_list_files` and `session_status`, strong file revisions,
conditional uploads and stale-save rejection across shared files. No private identifiers,
credentials or filesystem roots are included in the dashboard metadata.

Validation focused on the changed boundaries: 44 gateway tests, 48 MCP tests and three
CLI MCP-connect tests passed (95 total), plus formatting, warning-denied workspace/all-target
Clippy, 95 attributed assets, layering for 16 crates, sorted catalogs, licence inventory
and Wasm checks for eleven crates. The unrelated full CAD/kernel suite was not repeated.
The isolated candidate used a fresh test volume, loopback listener and disposable credential.
Real HTTP MCP modelling, PNG/STEP export, authentication/origin/path confinement, independent
sessions, restart persistence and operational logging/privacy passed. The new proof exercised
two sessions sharing a file, a rejected stale save with the in-memory 36000 mm3 model retained,
an unrelated export that cannot reset a stale baseline, conditional PUT responses 428/412/201,
internal-method rejection and dashboard login/filter/download/logout with credential separation.

Native browser checks in the in-app browser and Chrome/Vivaldi found and verified a fix for
form authentication: `Referrer-Policy: same-origin` preserves the required same-origin POST
Origin while suppressing external referrers. Actual dashboard screenshots use public example
models and real session metadata. The independent CAD browser rendered Sample Plate at 0.14.0.
Proofs and screenshots remain in ignored `target/workspace-proof`, outside the build context.

[Container workflow 39024407871](https://github.com/denara/solidcraft-unraid/actions/runs/39024407871)
rebuilt the full image and passed modelling/export, restart reopen, browser assets, logging/privacy
and workspace/concurrent-revision checks before publishing. Public Linux amd64 image:
`ghcr.io/denara/solidcraft-unraid:latest`, immutable tag
`sha-51b53cf9c562e14ae3fad5598631be1b5fc09241`.
Digest: `sha256:1a3b54ed9c363168e217ff332cdd65b405c0fc43063b8b1277a67d1de9938dbf`.
Both tags pulled anonymously using an empty Docker configuration; an anonymous registry
manifest request returned HTTP 200 with the matching digest, source label and architecture.

Archive: `target/solidcraft-unraid-workspace-51b53cf9.tar` (146,164,224 bytes), tagged
`solvecraft-unraid:workspace-51b53cf9`.
SHA256: `d0e70fe3ad985204878372328c2ed064b93db2381d7df1aff1e5a9bf4cd5a332`.

After a private data/config backup and an idle-process check, the sole local test runtime
`solvecraft-solvecraft-1` was replaced with the immutable public image. Health, authenticated
SDK modelling/PNG, read-only reopen of the known public 24000 mm3 saved example, dashboard
cookie login/API/logout and the actual independent browser CAD passed after replacement.
The data volume, MCP token, complete environment, user, ports/origins and security/resource
settings were preserved. The owned disposable workspace candidate was then stopped and removed
after fresh label/image/mount/port checks; its diagnostics were retained. Build containers
used automatic removal. No volumes were deleted or global prune used. Toolchain images,
build caches, private backups, proof fixtures and the previous image tagged
`solvecraft-unraid:rollback-before-workspace` remain available.

Limits: manual refresh, bounded inventory and a shared-token trust model; no filesystem lock
against external writers. Batch rollback cannot undo filesystem writes. To avoid bypassing
the new revision guards, the network gateway conservatively rejects multi-target URDF,
per-body DXF file output and PNG animation frame directories. Ordinary STEP/3MF/PNG and GIF
exports remain available. This adds no new design format or application version.

The canonical Community Applications template and original icon are unchanged, so no catalog
commit or portal action was required. No Unraid installation or nginx/DNS change was performed.
On Unraid, save active models, preserve/back up existing files and browser designs, then update
the container with its existing settings/data/token. Open `/workspace` and sign in with the
existing MCP token; reconnect MCP clients to discover the two new gateway tools.

## 2026-10-17 — Upstream 72145d4a with preserved Unraid extensions

Selected `72145d4aba05eab66e7a49b383bee9c9f5764da3` once at the start and merged it directly
into `codex/unraid-mcp-web`, advancing the validated upstream baseline from `c5992386`.
Origin's integration branch was synchronized and origin/main was an ancestor. Upstream PR2035
was confirmed merged at the selected commit. Later upstream movement is tracked separately.
The application remains version 0.14.0; this is a container snapshot, not an app release/tag.

This snapshot includes geometry and STEP-import corrections, sweep guide rails, clearance
and silhouette analysis, script/batch timings, a safer ZIP dependency, reader mutation
coverage, the original SVG icon system, translations, browser-local command bindings and
the ground-plane grid preference. All published fork extensions remain: independent web
CAD and MCP models, protected `/workspace`, authoritative session metadata, cookie/Bearer
separation, file confinement/revisions, operational category colors and token-location logs.

Resolved the agent-instruction conflict with all fork safeguards retained, accepted the
replacement of the superseded HID parser by the upstream pure-Rust shared input crate,
and regenerated shipped licences from the merged dependency graph including the gateway.
Two equivalent boolean simplifications satisfy warning-denied Clippy (mixed fractions and
STEP whole-sphere validation). The icon registry test caught a missing icon on the new
programmatic `inspect.silhouette` command; it now uses the established inspection icon.
No artwork or accepted review hashes were changed. Narrow Git attributes retain canonical
LF bytes for SVG masters and their palette, avoiding Windows CRLF hash/revision failures.

Validation was scoped to the changes, not the entire unrelated test suite:

- 402 selected Rust tests passed across gateway/MCP, all file readers, format/feature walks,
  expressions, confined file access, clearance/silhouette, sweep rails, sheet cuts, placed
  mirrors, timing, relevant kernel/STEP cases, icon rendering, navigation, shared HID input
  and CLI connections/results. Existing ignored cases remain ignored. The large-sphere
  distance regression passed in 229 seconds. The missing-icon failure was fixed and the
  affected gates/tests rerun, rather than suppressing or weakening the check.
- All-target workspace Clippy with warnings denied, formatting, 369 attributed assets,
  268 icon masters and their 13 Python tool regressions, sorted catalogs, 17-crate layering,
  regenerated licence inventory and twelve-crate Wasm checks passed. Linux amd64 CLI/gateway
  release and the independent Trunk browser build succeeded.
- The actual candidate used a fresh named volume, free loopback port and disposable token.
  Real HTTP MCP modelling at 24000 mm3, PNG/STEP, independent sessions, authentication/origin/
  path checks, restart reopen, category-color log/privacy checks and all workspace proofs
  passed, including stale-save rejection with the model retained and conditional uploads.
- Official MCP SDK 1.32.1 reopened eight public older designs at 24000 mm3, including the
  previous snapshot's format26 with its three pending changes. New native/3MF ZIP saves
  were verified; new format26 saves list five pending changes, adding `mirror-placements`
  and `sweep-guide-rails`. Batch profiling, a 1 mm3 clearance overlap and a 40x60 silhouette
  passed. A guide-rail frustum saved and reopened at 7329.7796 mm3 (analytic 7330.3829 mm3,
  within the upstream 0.2 percent mesh-volume tolerance) and produced an actual native PNG.
- The real browser rendered Sample Plate with the new icons. Native dashboard login and
  file search passed while MCP models stayed independent. Public-safe screenshots, models,
  logs and private local recovery data stay under ignored `target/unraid-update-72145d4a`,
  excluded from Git and container build contexts.

Before updating Unraid, save active models and back up server files and browser designs
separately. Preserve the existing data mapping, token and settings. Older format26 builds
may refuse files carrying the new pending markers; keep pre-update copies and the prior
image for rollback. No Unraid installation, nginx/DNS change or application release is
performed here. Registry publication, archive checksum, local replacement/cleanup and the
description-only catalog synchronization are recorded below after verification.

The additional browser regressions passed on the actual built site: its local command API
discovers commands, models/undoes/redoes a 6000 mm3 box, rejects invalid inputs and safely
drains 256 queued calls while refusing the 257th. All 19 offline/update scenarios passed
(21 page launches) in isolated Chromium with software graphics. A single upstream Python
trailing space was removed at the final staged-diff check; its 13 tool tests passed again.
No modelling behavior changed after the successful candidate proofs.

Publication passed [container workflow 39042081456](https://github.com/denara/solidcraft-unraid/actions/runs/39042081456)
from validated merge/source `fccb86ec42f0f97b5993b5a329c843ca6fab24b9`. The fresh CI image
passed HTTP MCP modelling/PNG/STEP, independent sessions, authentication/origin/path checks,
restart persistence, browser assets, logging/privacy and workspace/concurrent-revision
proofs before registry push. Public Linux amd64 image: `ghcr.io/denara/solidcraft-unraid:latest`,
immutable tag `sha-fccb86ec42f0f97b5993b5a329c843ca6fab24b9`.
Digest: `sha256:a981b6967f9167495cebd153fff284602a538d95ce806d83a26717eb15135305`.
Both tags pulled anonymously with an empty Docker configuration. An anonymous manifest
request returned HTTP 200 and matched the digest, source revision and architecture.

Archive: `target/solidcraft-unraid-upstream-72145d4a.tar` (148,038,144 bytes), tagged
`solvecraft-unraid:upstream-72145d4a`.
SHA256: `6409dc4f54c9fa322af60218d48580df96e14f6bc4bb05ecc593016a94b93404`.

The sole remaining local test runtime `solvecraft-solvecraft-1` runs the immutable public
image, healthy at 0.14.0. Private initial and fresh pre-replacement data/config backups and
`solvecraft-unraid:rollback-before-72145d4a` retain the prior working image. Idle-process
and unchanged-config checks preceded replacement. The data volume, MCP token, complete
environment, user, ports/origins and resource/security settings were preserved. Authenticated
SDK modelling/PNG, read-only reopen of the known public 24000 mm3 example, dashboard cookie
login/API/logout and the actual browser CAD passed after replacement. No real saved file
was overwritten by the proof. The owned idle candidate container and its now-unused prototype
image were removed only after fresh label/image/mount/port/process checks. Build/browser
check containers removed themselves. No volumes were deleted or global prune used;
toolchain images, build caches, test volumes, public fixtures, archives and private recovery
data remain available.

The canonical overview-only template change was synchronized to `denara/unraid-templates`
main as `69d444ad6b51a3b292e28d03ab5c5223df27a2b3`, after combined-image publication passed.
Anonymous retrieval of its public XML returned HTTP 200 and matched the canonical template.
It lists only the additional Unraid/MCP/workspace/file-protection/logging integration features
as bullets; original SolidCraft features and changes have an upstream link. Original authorship
and unofficial-distribution/trademark notices remain explicit. Runtime fields, the original
icon, catalog profile and licence are unchanged. No new portal submission or terms acceptance
was needed; catalog ingestion/cache refresh is separate from publishing this repository.

The final fetch observed one later upstream commit, `f7343e91` (PR1860, CI work-sharing only).
The selected snapshot remains fixed; that later change is left for the next update check.
No Unraid installation, nginx/DNS modification, application version bump or release tag was made.
To install on Unraid, save active work, preserve backups, update the existing container with
the same data/token/settings and reload the browser. The catalog description is available
through the refreshed Community Applications metadata.

## 2026-10-17: workspace login diagnostics

The validated upstream baseline stays `72145d4aba05eab66e7a49b383bee9c9f5764da3`.
This focused gateway correction preserves the published CAD and independent browser app.
The reported 403 came from opening Unraid's direct HTTP-IP WebUI link instead of the
configured HTTPS proxy address. Native MCP authentication remained functional. Private
deployment values and the persistent token are unchanged and are not published.

Workspace form rejections now report fixed, credential-free audit reasons and show a
German explanation with a reload link, including Origin/Host, cookie, expired/mismatched
CSRF, malformed form, rate and browser-capacity rejection. A still-valid login challenge
is reused across tabs without extending its expiry; successful submissions remain one-use.
Strict Origin/Host checks, HTTPS cookies, browser/MCP authentication separation and file
confinement are preserved. The deployment guide explains the local Unraid WebUI override.

All 47 gateway tests, gateway all-target Clippy with warnings denied, formatting and the
release build passed. An isolated candidate with fresh volume and disposable credential
passed actual MCP modelling/PNG/STEP, authentication, session separation, path checks,
restart persistence, category-color/privacy logs and the workspace/file-revision proofs.
The workspace proof now also covers a second login tab and actionable, private 403 pages.
Actual container logs contained the new rejection reasons without the test credential.
The real browser proved successful login from the first tab after opening a second one,
the explanation for a consumed form, and recovery using its reload link. Public-safe
evidence is under ignored `target/workspace-login-fix`, outside the container build context.
No Unraid installation or proxy change was performed. Publication and local refresh are
recorded after the exact-source container workflow passes.

Published source `25f3e2286b1bdeb4d44a5dce52f8466eabf85bd7` passed
[container workflow 39052067052](https://github.com/denara/solidcraft-unraid/actions/runs/39052067052),
including its actual-image modelling, persistence, authentication, file/origin, browser,
logging and extended workspace checks. Public tags are `ghcr.io/denara/solidcraft-unraid:latest`
and `sha-25f3e2286b1bdeb4d44a5dce52f8466eabf85bd7`; both pulled anonymously and the manifest
matched source, architecture and digest
`sha256:f25e7bbaf0c61bab22fdc093562bde75732ffa3b5eb1f5731ac4563052e49db9`.

Verified archive: `target/solidcraft-unraid-workspace-login-25f3e228.tar` (148,043,264 bytes),
tag `solvecraft-unraid:workspace-login-fix-25f3e228`;
SHA256 `79c9aba0573ce9a587760b9b7b6631d0d8ee009b476c86006152159361608d1b`.

The sole local runtime `solvecraft-solvecraft-1` now uses that immutable public image.
Fresh private backups and `solvecraft-unraid:rollback-before-workspace-login-fix` retain
the prior state. Idle/ownership checks preceded replacement; data volume, token, complete
environment, ports/origins, user and resource/security settings were verified unchanged.
Authenticated SDK modelling/PNG, read-only reopen of the known public 24000 mm3 fixture,
workspace cookie login/API/logout, health and actual browser CAD all passed after replacement.
The owned idle candidate and its unused prototype image were removed after those checks,
with diagnostics retained under ignored target. No volumes, toolchain images, build caches,
rollback image or backups were deleted. Catalog metadata is unchanged, so no catalog commit
was needed. No Unraid deployment, application version bump or release tag was made.
The login-address correction works with the prior image; update the installed container
when the improved rejection logs and explanations are desired.

## 2026-10-18: upstream 8f768b65 with all published integration features

Selected once after fetching: `8f768b65c801b255e48fd5892b3c50c136fa0992`
([merged PR1907](https://github.com/bherbruck/solidcraft/pull/1907)), advancing the
validated upstream baseline from `72145d4aba05eab66e7a49b383bee9c9f5764da3`.
The sole integration/publication branch remains `codex/unraid-mcp-web`, synchronized
with origin. Fork main was checked separately and is already an ancestor. The starting
published integration includes the `25f3e228` workspace-login diagnostics correction.
No additional branch, rewritten history, fork application release or release tag is made.
The upstream author's existing 0.15.0 version is retained.

The selected snapshot includes boundary loops/networks, grouped-profile/face extrusion,
rib direction and boolean/STEP corrections, constrained sketch dragging, dimensions and
loose-end tools, viewport picking/grid and toolbar/timeline changes, translations and the
web service-worker sign-in correction. Upstream's separate web-only Docker packaging is
retained alongside our combined gateway/web packaging; it does not replace the latter.
For product features and changes, the canonical Unraid Overview continues to link upstream
and lists only this fork's additional integration features, with original authorship and
unofficial status explicit. The template and original icon did not change in this update.

Resolved three conflicts: agent instructions preserve the fork's safety/privacy/update
rules, the upstream original `project` icon supersedes our equivalent silhouette assignment,
and the app keeps unsafe native crash/frame/Finder bridges omitted while retaining the
shared Rust HID changes. The new unsafe macOS 3Dconnexion framework bridge is likewise
omitted; its API returns Unsupported without invoking a callback or starting a thread.
A targeted regression and workspace forbid-unsafe lints cover this compatibility stub.
Linux/container CAD and input behavior are preserved. Licences were regenerated from the
merged dependency graph, including the gateway, without adding external dependencies.

All previously published gateway features remain: independent browser CAD and MCP models,
cookie-only workspace login (including actionable 403/audit reasons and cross-tab challenge
reuse), authoritative per-session file/dirty metadata, bounded slots, cookie/Bearer separation,
confined files, stale-save and HTTP revision checks, category colors and token-location logs.
Review of the new/changed commands found no new filesystem writer: sketch loose-end commands
read/mutate sketches; boundary surfaces and grouped-face extrusion mutate the document;
occurrence paths refer to model occurrences. Existing multi-output export guards remain.

Validation was scoped to the changed code:

- 457 selected Rust tests passed across geometry/network/section validation, sketch motion
  and ends, format/display/feature walks, boundary surfaces, STEP/trimmed projections,
  revolve/sweep and multi-profile/face/rib regressions, viewport/device navigation, dimensions,
  icons/localization, shared input, MCP, CLI and all 47 gateway tests. Existing ignored cases
  remain ignored. Unrelated whole-suite tests were not repeated.
- Workspace all-target Clippy with warnings denied, formatting, 377 attributed assets,
  original SVG icon checks, sorted catalogs, 18-crate layers, shipped licences and Wasm gates
  passed. Linux amd64 CLI/gateway release and the independent release browser bundle built.
- A fresh-volume, loopback-only candidate with disposable token passed real HTTP MCP
  modelling at 24000 mm3, PNG/STEP, independent sessions, authentication/origin/path checks,
  restart persistence, operational color/log privacy and the extended workspace test.
  Actual browser login, file filtering and CAD rendering at 0.15.0 passed.
- The official SDK reopened nine public older box designs at 24000 mm3, including the
  previous format26 with five pending markers, and the previous guide-rail model at
  7329.7796 mm3. Native and 3MF ZIP round trips passed. Loose ends/ties and a boundary-loop
  slab saved/reopened at 200 mm3. A new boundary network saved/reopened at 128.1018 mm2
  (within 0.1 percent of independent surface integration) and produced a real native PNG.
  The individual new public analytic oracle case83 also passed through the actual CLI.
- The built browser command API passed its actual model/undo/redo/error/queue proof.
  All 20 offline/update scenarios (22 launches) passed, including the new expired-sign-in
  scenario: it displays the sign-in page instead of serving a retained build past the gate.
  Screenshots, public models and logs stay under ignored `target/unraid-update-8f768b65`.
  Docker cp refuses staging into a read-only rootfs even at this tmpfs path; the public
  oracle JSONs were instead streamed into the writable tmpfs, preserving the security flag.

This snapshot writes `solidcraft/27`, with `boundary-surface-networks` and
`rib-normal-direction` pending. The previous five markers are folded into v26 by upstream.
Older saved files were verified in the new reader; previous builds cannot read new format27
files. Save active work and keep pre-update server/browser-design backups and the prior image
before a production update. No Unraid installation or nginx/DNS change is performed here.
Publication, archive checksum and the preserved local runtime/cleanup are recorded after the
exact-source container workflow passes. No catalog commit is needed for unchanged metadata.

Publication passed [container workflow 39108655415](https://github.com/denara/solidcraft-unraid/actions/runs/39108655415)
from validated merge/source `135d04e65f12702ac82c8d5f8b35b43b4f4d0ed2`.
The fresh CI image passed real HTTP MCP modelling/PNG/STEP, independent sessions,
authentication/origin/path guards, restart persistence, browser assets, operational log
privacy/colors and the extended workspace/revision proofs before registry push.
Public Linux amd64 tags: `ghcr.io/denara/solidcraft-unraid:latest` and immutable
`sha-135d04e65f12702ac82c8d5f8b35b43b4f4d0ed2`.
Digest: `sha256:34a81391af66de083e3369c89f74c168fc80d1df9da1c143050cf1a2cd2641f9`.
Both tags pulled anonymously using an empty Docker configuration; the anonymous manifest
matched digest, source revision and architecture.

Archive: `target/solidcraft-unraid-upstream-8f768b65.tar` (149,224,960 bytes), tagged
`solvecraft-unraid:upstream-8f768b65`.
SHA256: `2f8d9c913c7471a096616a49c1d1df7af059d6f3647dd65f8b227359b91a5d91`.

The sole local test runtime `solvecraft-solvecraft-1` now runs that immutable public image,
healthy at 0.15.0. Ownership/idle checks, fresh private data/config backups and
`solvecraft-unraid:rollback-before-8f768b65` preserve the prior state. The original data
volume, MCP token, complete environment, user, port/origin and resource/security settings
were verified unchanged. Authenticated SDK modelling/PNG, read-only reopen of the public
24000 mm3 fixture, workspace cookie login/API/logout and browser startup passed after
replacement. No real saved file was overwritten. The owned idle candidate and its untagged
unused prototype image were removed after ownership/image/volume/activity checks, with
final diagnostics retained. Build, extra-test and browser containers removed themselves.
No volumes were deleted or global prune used; toolchains, caches, backups and rollback
images remain. The canonical catalog template/icon are unchanged, so no new catalog commit
or submission was needed. No Unraid deployment, nginx/DNS change or fork release was made.

The final fetch observed one later upstream commit, `b685b7301f35948ab75015d48ec8b89cfd8252b7`
(horizontal-pan direction preference, PR2047). The chosen and validated snapshot remains
fixed; the later change is left for the next scheduled check. To install, save active work,
back up server and independent browser designs, update the existing Unraid container while
preserving data/token/settings, and reload the browser. Keep pre-update files for rollback:
new format27 designs are not readable by the previous build.

The actual local browser also rendered Sample Plate at 0.15.0 after replacement; its public-safe screenshot is retained in the ignored proof directory.

## 2026-10-18 — live workspace, project groups and saved properties

This integration update retains the validated upstream snapshot `8f768b65` and all
published HTTP MCP, browser CAD, workspace, file-revision and logging behavior.
The independent read-only dashboard now receives cookie-authenticated server-sent
events, with bounded connections and one shared change monitor. The small browser
client is Rust/Wasm; it preserves search input, folder state and dialogs during pushes.
Graceful shutdown closes streams promptly, and valid remembered logins reconnect
without a page reload, including after consecutive container restarts.

Virtual groups use existing parent directories or exact model/export filename stems;
no saved file or MCP path is moved. File details show bounded, whitelisted properties
from saved JSON/native ZIP designs without loading geometry. Original SolidCraft icon
masters and their palette are reused. Browser logins optionally persist for seven days,
30 days or until revoked, using hashed random identifiers in a private mode-0600 store
outside shared files. The MCP token is never retained in browser storage.

Validation on the development computer: 71 gateway tests, scoped native/Wasm clippy
with denied warnings, formatting, asset/icon attribution, layering, sorted catalogs,
shipped licenses and the 13-crate Wasm check. A fresh-volume isolated container passed
real HTTP MCP modelling/PNG/STEP, independent sessions, authenticated workspace and
shared revisions, live file creation/replacement, grouping, saved properties, logout
revocation, remembered-login restart/revocation and operational log privacy/colors.
The existing public 24000 mm3 fixture reopened after restart. The actual browser showed
new saved files and unsaved session state without reloading, preserved typed search and
collapsed groups across two restarts, and rendered the details dialog and independent
CAD sample. The two final isolated restarts and their login checks completed in 2.63 s.
An earlier log-check invocation lacked its documented restart precondition; after the
candidate restart, the complete log check passed. No unrelated geometry suite was rerun.

Private evidence, screenshots and runtime backups are under the ignored
`target/workspace-live-20261018/` directory. The public container workflow now checks
the Rust client assets, live workspace proof and remembered-login restart proof before
registry publication. The canonical Unraid Overview remains a product description:
upstream CAD features are linked, and only the unofficial integration additions are
listed separately. Publication, archive checksum, catalog synchronization and local
runtime replacement are recorded after their final checks. No Unraid installation,
nginx/DNS change, application release or design migration is performed.

The same update was extended before image publication with real PNG thumbnails,
a subtly separate file-explorer surface and **Bearbeiten** links. The intermediate
source `19337a0b` was preserved; its container workflow was intentionally cancelled
before registry publication so the requested additions could ship together.
PNG inputs are fully decoded under file/dimension/memory limits and re-encoded as
small static thumbnails without ancillary metadata. Cookie-bound one-use design
handoffs expire after 120 seconds, enforce ownership and file revision, and hold a
bounded memory permit until the response is consumed or abandoned. No server file is
changed. The original CAD `doc.open` opens JSON/native ZIP designs as independent
browser files with cryptographically unique names, preserving existing browser work.
Companion linked-design files are not silently fetched and browser edits are not
automatically saved back to the server.

Final relevant checks: 85 gateway tests, six browser-import tests, native clippy for
the changed apps, scoped Wasm clippy, formatting, licensing/assets/icons/layers, both
Trunk release builds, actual browser API/queue behavior and the complete 20-case
offline/update regression. The existing unrelated IO Wasm-only clippy warning is
outside the scoped browser lint; no kernel/geometry code was changed. Two redundant
browser install-prompt error conversions were removed without changing behavior.
The isolated candidate passed the extended real MCP/live/file-revision proof with a
rendered PNG preview, one-use native transfer, replay rejection, unchanged saved bytes
and unchanged MCP model. Remembered login/revocation/restarts and operational logging
passed again. The actual browser rendered the thumbnails and new surface, opened the
box model through the clicked edit link, and opened a public native ZIP surface design;
handoff fragments disappeared from the address bar. Public-safe screenshots and all
checks remain under `target/workspace-live-20261018/`.

Publication passed [container workflow 39131938693](https://github.com/denara/solidcraft-unraid/actions/runs/39131938693)
from validated source `4bb74c6bd236a595e6bf9cc10314363151c69297` on
`codex/unraid-mcp-web`. The fresh CI image passed real MCP modelling/PNG/STEP,
restart persistence, browser assets, logging/privacy, concurrent file revisions,
live workspace/preview/import checks and remembered-login restart/revocation before
publication. Public Linux amd64 tags are `ghcr.io/denara/solidcraft-unraid:latest`
and immutable `sha-4bb74c6bd236a595e6bf9cc10314363151c69297`.
Digest: `sha256:234fdd6cc3f68ce86f67e9d53ca32f0a445fa15ee5b6ca6e4d84cf8e54eb5a91`.
Both tags pulled anonymously with an empty Docker configuration; the anonymous
registry manifest matched the source, architecture and local image digest.

Archive: `target/solidcraft-unraid-workspace-live-20261018.tar` (150,417,408 bytes),
tagged `solvecraft-unraid:workspace-live-20261018`.
SHA256: `de40ea9b4c8a857ed7a39bec41f475c20d1a132c042641fa52275ed0554d3355`.

The sole remaining local test container `solvecraft-solvecraft-1` runs the immutable
public image, healthy at 0.15.0. Fresh private data/config backups and the prior
image `solvecraft-unraid:rollback-before-workspace-live-20261018` are retained.
The data volume, MCP token, complete runtime environment, user, port/origin settings
and resource/security limits were verified unchanged. Authenticated MCP modelling
and PNG rendering, read-only reopening of the public 24000 mm3 fixture, workspace
cookie login/logout, saved properties, the SSE endpoint, Rust browser assets and
independent CAD startup passed after replacement. No real saved file was overwritten.
The owned idle candidate and its three unused prototype images were removed after
label, image, volume and activity checks; diagnostics remain in the ignored proof
directory. No volumes or unrelated Docker resources were removed. Build caches,
toolchain images, backups and rollback images remain; no global prune was used.

The canonical seven-bullet Overview was synchronized to `denara/unraid-templates`
on `main` in commit `4cac094`, preserving the original icon, catalog profile,
license and other template settings. No new CA submission or application release
was created. The final fetch observed upstream/main at
`2b8e85a7c60b3cff0ef694d26a12ccadb304d345`; the validated CAD baseline remains
`8f768b65c801b255e48fd5892b3c50c136fa0992`. Later upstream work is deferred to a
separate validated update. Fork `origin/main` remains an ancestor of this branch.
To install, save active work, update the existing Unraid container while retaining
its data/token/settings and reload the browser. Browser editing opens an independent
copy and does not save changes back to the server. No Unraid deployment, nginx/DNS
change or file migration was performed.

## 2026-10-19 — upstream snapshot 5122b98a, SolidCraft 0.16.2

Merged the fixed snapshot `5122b98af3fc5fe287c2e6d4beee8587a503244b` directly into
`codex/unraid-mcp-web`, advancing the validated CAD baseline from `8f768b65`.
The selected upstream range contains 90 commits; upstream CAD features and changes
are described by the [original project](https://github.com/bherbruck/solidcraft).
The tree began clean and matched the published integration branch. Fork main is
already an ancestor. Published merge history and all HTTP MCP/workspace extensions
are preserved. Nextest scheduling, private/local ignores and fork agent instructions
were retained when resolving conflicts; shipped notices were regenerated with the
HTTP gateway and Rust workspace client included. New image codec dependencies are
permissively licensed; unrelated dependency upgrades were not introduced.

Two integration corrections were required. A boolean simplification leaves the new
agent-chat paste behavior unchanged while satisfying clippy. Upstream's new ambient
occlusion prevented even an unoccluded viewport from compiling on OpenGL/WebGL:
GLSL cannot load a depth texel directly. A failing pure translation regression and
actual GPU captures reproduced this. The prepass now keeps a bounded RGBA8 copy of
24-bit depth for portable color-texture loads, while depth testing retains its
original precision and direction. All seven actual OpenGL capture cases passed
with the correction, and the real browser rendered Sample Plate with contact
shading enabled. Geometry/kernel behavior was not patched.

File-writing review found no new output commands: the added joint-edit/view commands
are memory operations. Matrix placement on STEP insertion retains its existing
confined input path. Save As warm-cache changes write inside the same native file,
without new sibling outputs. Existing multi-output export restrictions, authoritative
session status and shared HTTP/MCP revision checks remain in place. The protected
live dashboard, remembered login, project groups, metadata, PNG previews and expiring
one-use browser-copy handoffs are retained; browser editing remains independent.

Relevant local checks passed: workspace-wide native clippy, formatting, 385 attributed
assets, 268 original icon masters, layers, sorted catalogs, shipped notices and the
13-crate Wasm build. Tests include 85 gateway cases, 49 MCP cases, six browser-import
cases, the GLSL regression, seven GPU capture cases, document-format/joint migration,
14 3MF cases, changed geometry helpers/kernel cases, 25 occurrence/matrix cases,
102 joint cases, 14 browser-visibility cases, warm Save As caches and changed browser
UI/attachment/paste/theme/navigation behavior. Focused test binaries were reused for
extra joint/visibility checks while the browser release built. No unrelated full
geometry suite was run. The actual browser API/queue proof and all 20 offline/update
cases passed. Initial lint/render failures and final passing logs remain under the
ignored `target/unraid-update-5122b98a/` directory.

A fresh-volume candidate on a free loopback port passed actual HTTP MCP sketch/
extrude modelling at 24000 mm3, PNG/STEP, independent sessions, authentication,
origin/path denial, persistence after restart, logging/privacy/colors, workspace
revision conflicts, live file events, saved properties, bounded PNG previews and
cookie/Bearer separation. Remembered login and durable logout revocation passed
across two isolated restarts. The official SDK reopened three public older designs,
including format27 pending boundary surfaces, verified 24000 mm3 and 200 mm3 solids
and a 128.1018 mm2 surface, and round-tripped native/3MF files. A rigid matrix placement
reopened at the independently expected center [9.5,21,30.5] mm. The actual browser
showed live workspace/model properties at format28 and opened the migrated native
file as an independent CAD copy, consuming its one-use fragment.

New native saves use `solidcraft/28` with `joint-expressions`, `joint-origin-edge`
and `joint-origin-frame-x` pending. Previous builds cannot read format28 files.
Before an Unraid update, save active work and keep pre-update backups of both server
files and independent browser designs, along with the previous image. No Unraid
installation, nginx/DNS change, application release or file migration is performed
by this update task. Publication, archive checksum and local replacement are recorded
after the exact-source container workflow and anonymous download checks pass. The
canonical Unraid product Overview is unchanged, so no catalog commit is needed.
Publication passed [container workflow 39218638514](https://github.com/denara/solidcraft-unraid/actions/runs/39218638514)
from validated merge/source `36447e46d0be72c955783400f7758b59d9cb2f67`.
The fresh CI image passed real MCP modelling/PNG/STEP, independent sessions,
authentication/origin/path guards, restart persistence, browser assets, operational
logging/privacy, shared revisions, live workspace/preview/browser-copy checks and
remembered-login restart/revocation before registry push. Public Linux amd64 tags:
`ghcr.io/denara/solidcraft-unraid:latest` and immutable
`sha-36447e46d0be72c955783400f7758b59d9cb2f67`.
Digest: `sha256:083abb7e0aa0dcb1b1a81ccfca7556398316dee9f53b7722832aabad89506787`.
Both tags pulled anonymously using an empty Docker configuration; the anonymous
registry manifest matched source, architecture and digest.

Archive: `target/solidcraft-unraid-upstream-5122b98a.tar` (151,325,184 bytes),
tagged `solvecraft-unraid:upstream-5122b98a`.
SHA256: `060307a605d33d01929146ad1e9700d60d4dc79e0dfd1a22a677bc1e47755c3a`.

The sole remaining local test runtime `solvecraft-solvecraft-1` is healthy at 0.16.2
on the immutable public image. Fresh private data/config backups and
`solvecraft-unraid:rollback-before-5122b98a` retain its former passing image/state.
Its data volume, MCP token, complete environment, user, port/origin settings and
resource/security limits were verified unchanged. Authenticated SDK modelling/PNG,
read-only reopening of the known public 24000 mm3 fixture, workspace browser-cookie
login/logout, saved properties, SSE, Rust client assets and independent browser
startup passed after replacement. No real saved file was overwritten. The owned
idle candidate and its unused prototype image were removed after label, image,
volume and activity checks, with diagnostics retained in the ignored task directory.
Build and browser-test containers removed themselves. No volumes or unrelated
resources were removed; toolchains, build caches, private backups and rollback
images remain. No global prune was used.

After publication, the canonical XML/icon still exactly matched the public catalog
at `denara/unraid-templates` main `4cac0942acd84241bc659c2b8eecac7f85f6eec1`.
The profile and license are unchanged; no new catalog commit or submission was
needed. The final fetch observed one later upstream commit,
`5997d28de73eb7bfc746652dcd4af90f7a5805a7` (STEP instances reuse orientation,
PR2875). It remains for the next fixed-snapshot update. The selected and validated
baseline stays `5122b98af3fc5fe287c2e6d4beee8587a503244b`.
To install on Unraid, save active work, back up server files and independent browser
designs, update the existing container while preserving its data/token/settings,
and reload the browser. Keep pre-update designs for rollback: new format28 files
cannot be read by the previous build. No Unraid deployment or nginx/DNS change was
performed; browser-copy edits still do not write back to server files automatically.
