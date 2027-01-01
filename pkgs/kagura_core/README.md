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
| [packing](packing.lyr) | rectangles in a larger one, by MaxRects |
| [vector](vector.lyr), [polygon](polygon.lyr), [math3d](math3d.lyr) | vectors in two and three dimensions, polygons, quaternions |
| [sweep](sweep.lyr) | when moving circles and spheres hit something, and rays |
| [physics2d](physics2d.lyr), [broadphase](broadphase.lyr), [solver](solver.lyr), [sleep](sleep.lyr) | circles and boxes that do not turn, contacts, friction, bodies at rest |
| [forces](forces.lyr), [ccd](ccd.lyr) | forces and impulses, and fast circles that do not pass through walls |
| [ecs](ecs.lyr) | entities with optional parts. This one is not from MoonBit |
| [numbers](numbers.lyr) | what the others share |

The caller owns all memory. A world is a slice of `body`, and `step_2d_grid` takes the slices for contacts and for the grid. Nothing here allocates.

## Licence

Apache-2.0, as kagura.
