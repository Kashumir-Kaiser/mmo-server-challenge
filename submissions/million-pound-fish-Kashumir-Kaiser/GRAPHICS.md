# Million-Pound Fish — coastal pixel art

This branch changes the browser presentation only. The authoritative terrain,
Rust workspace, bot protocol, build, and challenge transport remain unchanged.

## Art direction
- Warm timber cottages with four roof palettes, lit windows, chimneys and porches.
- Planked piers, crates, barrels, signposts, rocks, flowers and coastal trees.
- Seafoam shoreline edges, grassy islands, turquoise sea and a dark deep-lake palette.
- Four-direction, eight-frame distance-driven walking cycles with persistent facing,
  separate near/far legs, counter-swing arms, and contact/passing poses.
- Five fishing body poses: windup, cast, brace, hard pull, recovery. Rod curvature,
  line slack, fish tail cadence, spray, and skiff rocking scale with the server's
  fish weight. Round progress briefly strengthens the reeling pose. A landing
  arc is triggered only by the server-confirmed personal payout.
- Seven decorative village occupations: fishmonger, rodsmith, innkeeper,
  harbormaster, elder, dockhand, villager. Occupation silhouettes, props, short
  deterministic walking paths and work loops; nearby-only golden NPC labels.
  These are not joinable entities, shops, quests, or server actors.
- Skiff wake, swim-kick and water ripples. Helpers and intruders retain role colors.
- Large, separately colored million-pound fish. All effects are decorative.
- Settlement props are deterministic and noninteractive. They never change
  walkability, hotspots, layer permissions, positions or catches.

## Rendering budget
- Existing 384 x 256 logical pixel canvas; browser CSS scales it.
- One 512 x 512 procedurally rasterized sprite atlas (~1 MiB RGBA).
- 8 x 8 tile chunks (256 x 256 pixels). A 16-entry LRU with recycled canvases
  limits raw chunk RGBA to 4 MiB, excluding browser backing/driver overhead.
- At most six visible static chunk blits per frame. Animated water uses one
  small sprite per selected visible cell. Anglers use cached sprites and are
  culled outside the viewport; there is no per-pixel actor rasterization in
  the frame loop. No third-party dependencies or additional game packets.
- Chunk caches are reused when diving/surfacing. Animation derives from local
  time and already-received positions. It does not advance simulation time.

## Checks
Run with Node 22+ from the submission directory:
    node tools/check-art.mjs

This headless mock checks all actor layers/roles/directions, ordinary/boss fish,
150 terrain transitions, all 64 villages over 11 seconds, all nine walk poses,
weight-scaled fishing phases, landing, bounds and the canvas allocation ceiling.
It does not measure browser FPS or replace live visual/multiplayer testing.
Use the existing README bridge instructions to play in a browser.
