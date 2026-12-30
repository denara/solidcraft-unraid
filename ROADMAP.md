# SolidCraft roadmap

Fork deployment addition: a Linux container packages the independent web app and an
authenticated Streamable HTTP adapter for the existing headless MCP CLI. Separate CAD
sessions share explicitly saved files on a persistent volume; see [Unraid setup](docs/unraid.md).
The gateway also records authentication outcomes and actual session/process-slot lifecycle
with timestamps, severity labels and icons, while omitting sensitive data and routine traffic.
Its protected `/workspace` page lists saved files and actual per-session model/dirty state,
with independent browser authentication, downloads and optimistic file revisions shared by
MCP and HTTP uploads. Browser CAD remains independent; see the Unraid setup for limits.
The dashboard also provides cookie-authenticated server-push updates, virtual project
groups, bounded saved-design metadata, original upstream icons and optional remembered
browser logins, plus validated PNG thumbnails and a protected shortcut to open native
models as independent browser copies. Grouping preserves existing files and paths;
no migration is required. Browser edits are not automatically saved back to the server.
The dashboard supports manual real-project creation and bounded multi-file uploads by
file picker or drag and drop, explicit overwrite/skip decisions with batch-only apply-all,
and cached free space for the shared-data volume.
The integration also retains read-only live previews of unsaved MCP models. Its file
management now supports explicitly confirmed deletion of files and real folders with
active-project/revision protection, plus bounded server-streamed ZIP64 folder downloads.
Empty folders are included; virtual legacy groups never receive bulk deletion actions.
Compact real-folder actions precede the file-table headings without repeating the project name.
Fork deployment status updated 2026-11-04; upstream CAD milestones remain below.
Requested upstream updates use the repository's
[update skill](.agents/skills/update-solvecraft-unraid/SKILL.md), with a fixed target snapshot,
isolated validation and local-only private deployment settings.
The container's validated upstream baseline is `9f5429a5` (SolidCraft 0.77.0, native format 107, previously `3aa20ac3`);
the Linux image passes the changed CAD/UI tests and real web/MCP, restart and old-design
compatibility checks. See [update records](docs/unraid-updates.md).

## What SolidCraft is

SolidCraft is open-source parametric 3D CAD written in Rust. You can sketch a part, constrain it,
build features and change a parameter to rebuild the timeline. The desktop app, browser app,
command-line tool and MCP server share the same modelling commands. [Try the browser app](https://solidcraft.io/app).

## Works today

- Model parts with constrained sketches, extrude, revolve, loft, sweep, holes, threads, patterns
  and blends. Drive dimensions with parameters and configurations. [Modelling guide](docs/book/src/guide/features.md) · [Parameters](docs/book/src/guide/parameters.md)
- Build surfaces with patch, trim, stitch and thicken. Model sheet-metal flanges and hems,
  unfold a part and export a flat pattern to DXF. [Command reference](docs/features.md) · [Sheet metal](docs/book/src/guide/sheet-metal.md)
- Place components in assemblies, connect them with joints, and create motion studies and
  exploded views. [Assemblies](docs/book/src/guide/assemblies.md)
- Create drawing sheets with projected and section views, dimensions, balloons and title
  blocks. Export sheets as PDF, SVG, PNG or DXF. Render product images with materials, studio
  lighting and environment maps. [Command reference](docs/features.md) · [Render workspace](docs/render-workspace.md)
- Exchange solids and assemblies through STEP, read FreeCAD and Rhino designs, and exchange
  meshes through 3MF, STL and OBJ. Desktop **Send to Slicer** passes selected bodies to a
  slicer. The guide lists read and write support for each format and the handoff options.
  [Import and export](docs/book/src/guide/files.md)

## In progress now

The milestones show the open issues and completed work for each area. Follow the issues for
the tools you use, or a release's notes to see which changes shipped together.

| Area | Live milestones |
|---|---|
| Part design | [Sketching](https://github.com/tangency-labs/solidcraft/milestone/14), [Solid modeling](https://github.com/tangency-labs/solidcraft/milestone/2), [Surfacing](https://github.com/tangency-labs/solidcraft/milestone/16), [Sheet metal](https://github.com/tangency-labs/solidcraft/milestone/15) |
| Assemblies and documentation | [Assemblies & joints](https://github.com/tangency-labs/solidcraft/milestone/3), [Drawings](https://github.com/tangency-labs/solidcraft/milestone/8) |
| Data and presentation | [Import & export](https://github.com/tangency-labs/solidcraft/milestone/5), [Scan to CAD](https://github.com/tangency-labs/solidcraft/milestone/20), [Rendering & materials](https://github.com/tangency-labs/solidcraft/milestone/17) |
| App and automation | [Interface, web app & plugins](https://github.com/tangency-labs/solidcraft/milestone/4), [AI agents & MCP](https://github.com/tangency-labs/solidcraft/milestone/18) |

## Next

The plan is to add CamCraft as a workspace inside SolidCraft for CNC machining.
The [Craft bridge proposal](docs/rfcs/0001-craft-bridge.md) describes an earlier plan
for two separate applications.

Other proposed work and its discussion can be found in the [full milestone list](https://github.com/tangency-labs/solidcraft/milestones)
and the [issue tracker](https://github.com/tangency-labs/solidcraft/issues).

## How releases work

- The [latest stable release](https://github.com/tangency-labs/solidcraft/releases/latest)
  has downloads and release notes. The [release history](https://github.com/tangency-labs/solidcraft/releases)
  also lists pre-releases.
- SolidCraft offers an update when a newer stable release is available. You choose whether
  to install it. The available options depend on your platform and package.
  [Updates and privacy](docs/book/src/guide/updates.md)
- Current builds upgrade older design formats on open. A design saved in a newer format opens
  with a warning. A feature this build cannot read stays on the timeline with an error.
  Saving preserves the newer format number and the data this build cannot read.
  [Design file compatibility](docs/book/src/guide/files.md)

## Licence

SolidCraft is available under the [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) licence,
at your option. Versions already released stay available under those licences permanently.

## How to follow along

- [Developer roadmap, known limitations and historical plans](docs/roadmap-detail.md)
- [Contributing](CONTRIBUTING.md)
- [Community Discord](https://discord.gg/FtU4NQNVDH)
