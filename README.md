# Chaikin's Algorithm

An interactive Rust application that demonstrates Chaikin's corner-cutting algorithm. Place control points on the canvas and watch the application repeatedly subdivide them into a smooth curve.

Project repository: [chaikin](https://learn.zone01oujda.ma/git/iallaoui/chaikin)

## Project objective

The goal is to visualize the steps of Chaikin's algorithm. For each adjacent pair of points, the algorithm creates two new points at 25% and 75% along the segment. For an open curve with more than two points, one iteration produces `2N - 2` points from `N` input points. Repeating this process smooths the curve.

## Features

- Add control points with the left mouse button; each point is shown as a small circle.
- Press Enter to animate the subdivision steps. The animation loops after step 7.
- A single control point remains displayed on its own; two control points form a straight line.
- Press Enter before adding points to see a prompt; you can still add points afterward.
- Clear the canvas and start again.

## Controls

| Input | Action |
|---|---|
| Left mouse button | Add a control point |
| Enter | Start or restart the animation |
| C | Clear all points |
| Escape | Quit |

## Requirements

- Rust and Cargo

## Run

```bash
cargo run
```

## Tests

Run the unit tests with:

```bash
cargo test
```

The tests cover the generated coordinates after one iteration, the point count for an open curve, and inputs containing zero, one, or two points.

## Team

- [Imran Allaoui]- `@iallaoui`
- [Othmane Benmbarek] - `@obenmbar`
- [Aymane Bouzerda] - `@abouzerd`
