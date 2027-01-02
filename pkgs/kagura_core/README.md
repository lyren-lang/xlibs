# kagura_core

Port of parts of `core` of the game engine [kagura](https://github.com/mizchi/kagura/tree/main/core), which is written in MoonBit. It has no crate to compare with. Kagura builds it for Wasm and compares the answers with those of MoonBit, bit for bit.

```
let env.deps.kagura_core.random

let s      := random.rng_seed 1;
let (s, n) := random.rng_below s 1000;   // 488
```

Each module is a library of its own, such as `external (package := "kagura_core", name := "random")`.

| Module | Covers |
| --- | --- |
| [random](random.lyr) | numbers from a seed, weighted choice, shuffling |
| [timestep](timestep.lyr) | updates at a fixed rate for frames of any length |
| [input](input.lyr) | pressed, held and released buttons |
| [grid](grid.lyr), [pathfind](pathfind.lyr) | distances and lines on a board, A*, and reach with a cost for each cell |
| [walls](walls.lyr) | walls on a board: contact, line of sight, sliding along them |
| [packing](packing.lyr) | rectangles in a larger one, by MaxRects |
| [vector](vector.lyr), [polygon](polygon.lyr), [math3d](math3d.lyr) | vectors in two and three dimensions, polygons, quaternions |
| [sweep](sweep.lyr) | when moving circles and spheres hit something, and rays |
| [physics2d](physics2d.lyr), [obb](obb.lyr), [broadphase](broadphase.lyr), [solver](solver.lyr), [sleep](sleep.lyr) | circles, boxes with and without rotation, contacts, friction, bodies at rest |
| [joints](joints.lyr) | two bodies held at a distance or on one point, rigid or as a spring |
| [forces](forces.lyr), [ccd](ccd.lyr) | forces, impulses and moving platforms, and fast circles that do not pass through walls |
| [physics3d](physics3d.lyr), [boxes3d](boxes3d.lyr), [contact3d](contact3d.lyr), [grid3d](grid3d.lyr), [solver3d](solver3d.lyr), [joints3d](joints3d.lyr), [sleep3d](sleep3d.lyr), [ccd3d](ccd3d.lyr) | balls that roll, boxes that do not turn and boxes that do in three dimensions, with joints between them, bullets and platforms that the host moves, as `step_3d` |
| [ecs](ecs.lyr) | entities with optional parts. This one is not from MoonBit |
| [angle](angle.lyr) | sine and cosine, with the same bits as MoonBit on Wasm up to 2^19 quarter turns |
| [numbers](numbers.lyr) | what the others share |

The caller owns all memory. A world is a slice of `body`, and `step_2d_grid` takes the slices for contacts, for the grid and for joints, which may be empty. `step_3d` takes the slices for the extents of the bodies, for contacts, for the grid and for joints. It answers `nowhere` and changes no body if they are too short. Nothing here allocates.

## Licence

Apache-2.0, as kagura.
