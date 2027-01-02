// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
//! The NexusLink 02 "crossed link" mark: two blue-glass arcs crossing into an
//! X, four cyan bars, four endpoint dots and a glowing cyan core. The geometry
//! is the official SVG set (assets/brand/svg/), reduced to filled outlines on
//! a 100x100 design grid so the tray, window and toast icons, the .exe icon,
//! the Linux hicolor icons, Icons.qml and the symbolic SVG are all the same
//! mark at any size. Small sizes use the three-outline form (arcs + core) so
//! the thin bars and dots don't disappear into noise.

use miniz_oxide::deflate::compress_to_vec_zlib;

/// Supersampling per axis when rasterizing an outline.
const SS: usize = 3;
/// From this many device pixels up the full mark is drawn.
#[allow(dead_code)]
pub const KNOCKOUT_FROM: usize = 32;

/// Blue glass arc, bright and dark ends of the official gradient.
const ARC_LIGHT: [f32; 3] = [0x2F as f32, 0x74 as f32, 0xBD as f32];
const ARC_DARK: [f32; 3] = [0x06 as f32, 0x1A as f32, 0x35 as f32];
/// Cyan bars, endpoint dots and the core.
const BAR: [f32; 3] = [0x54 as f32, 0xEF as f32, 0xF6 as f32];
const CORE: [f32; 3] = [0x8F as f32, 0xF7 as f32, 0xF6 as f32];

mod outlines {
    /// Every element of the mark, from 32 device pixels up.
    pub const FULL: &[&[(f32, f32)]] = &[
            &[(22.25, 30.91), (20.98, 29.47), (20.21, 27.71), (20.03, 25.79), (20.45, 23.91), (21.43, 22.25), (22.87, 20.98), (24.64, 20.21), (26.55, 20.03), (28.43, 20.45), (30.09, 21.43), (31.11, 22.27), (32.16, 23.16), (33.20, 24.07), (34.25, 25.00), (35.28, 25.94), (36.32, 26.90), (37.35, 27.88), (38.38, 28.86), (39.40, 29.87), (40.43, 30.88), (41.45, 31.91), (42.47, 32.94), (43.48, 33.99), (44.50, 35.04), (45.51, 36.10), (46.52, 37.17), (47.53, 38.25), (48.54, 39.33), (49.54, 40.41), (50.54, 41.49), (51.54, 42.58), (52.54, 43.67), (53.54, 44.76), (54.54, 45.84), (55.53, 46.93), (56.52, 48.01), (57.51, 49.09), (58.50, 50.16), (59.49, 51.23), (60.47, 52.29), (61.45, 53.35), (62.43, 54.39), (63.41, 55.42), (64.39, 56.45), (65.36, 57.46), (66.33, 58.46), (67.30, 59.44), (68.26, 60.41), (69.23, 61.36), (70.19, 62.30), (71.14, 63.22), (72.09, 64.12), (73.04, 65.00), (73.98, 65.86), (74.92, 66.69), (75.86, 67.50), (76.79, 68.29), (77.75, 69.09), (77.75, 69.09), (79.02, 70.53), (79.79, 72.29), (79.97, 74.21), (79.55, 76.09), (78.57, 77.75), (77.13, 79.02), (75.36, 79.79), (73.45, 79.97), (71.57, 79.55), (69.91, 78.57), (68.89, 77.73), (67.84, 76.84), (66.80, 75.93), (65.75, 75.00), (64.72, 74.06), (63.68, 73.10), (62.65, 72.12), (61.62, 71.14), (60.60, 70.13), (59.57, 69.12), (58.55, 68.09), (57.53, 67.06), (56.52, 66.01), (55.50, 64.96), (54.49, 63.90), (53.48, 62.83), (52.47, 61.75), (51.46, 60.67), (50.46, 59.59), (49.46, 58.51), (48.46, 57.42), (47.46, 56.33), (46.46, 55.24), (45.46, 54.16), (44.47, 53.07), (43.48, 51.99), (42.49, 50.91), (41.50, 49.84), (40.51, 48.77), (39.53, 47.71), (38.55, 46.65), (37.57, 45.61), (36.59, 44.58), (35.61, 43.55), (34.64, 42.54), (33.67, 41.54), (32.70, 40.56), (31.74, 39.59), (30.77, 38.64), (29.81, 37.70), (28.86, 36.78), (27.91, 35.88), (26.96, 35.00), (26.02, 34.14), (25.08, 33.31), (24.14, 32.50), (23.21, 31.71), (22.25, 30.91)],
            &[(69.91, 21.43), (71.57, 20.45), (73.45, 20.03), (75.36, 20.21), (77.13, 20.98), (78.57, 22.25), (79.55, 23.91), (79.97, 25.79), (79.79, 27.71), (79.02, 29.47), (77.75, 30.91), (76.79, 31.71), (75.86, 32.50), (74.92, 33.31), (73.98, 34.14), (73.04, 35.00), (72.09, 35.88), (71.14, 36.78), (70.19, 37.70), (69.23, 38.64), (68.26, 39.59), (67.30, 40.56), (66.33, 41.54), (65.36, 42.54), (64.39, 43.55), (63.41, 44.58), (62.43, 45.61), (61.45, 46.65), (60.47, 47.71), (59.49, 48.77), (58.50, 49.84), (57.51, 50.91), (56.52, 51.99), (55.53, 53.07), (54.54, 54.16), (53.54, 55.24), (52.54, 56.33), (51.54, 57.42), (50.54, 58.51), (49.54, 59.59), (48.54, 60.67), (47.53, 61.75), (46.52, 62.83), (45.51, 63.90), (44.50, 64.96), (43.48, 66.01), (42.47, 67.06), (41.45, 68.09), (40.43, 69.12), (39.40, 70.13), (38.38, 71.14), (37.35, 72.12), (36.32, 73.10), (35.28, 74.06), (34.25, 75.00), (33.20, 75.93), (32.16, 76.84), (31.11, 77.73), (30.09, 78.57), (30.09, 78.57), (28.43, 79.55), (26.55, 79.97), (24.64, 79.79), (22.87, 79.02), (21.43, 77.75), (20.45, 76.09), (20.03, 74.21), (20.21, 72.29), (20.98, 70.53), (22.25, 69.09), (23.21, 68.29), (24.14, 67.50), (25.08, 66.69), (26.02, 65.86), (26.96, 65.00), (27.91, 64.12), (28.86, 63.22), (29.81, 62.30), (30.77, 61.36), (31.74, 60.41), (32.70, 59.44), (33.67, 58.46), (34.64, 57.46), (35.61, 56.45), (36.59, 55.42), (37.57, 54.39), (38.55, 53.35), (39.53, 52.29), (40.51, 51.23), (41.50, 50.16), (42.49, 49.09), (43.48, 48.01), (44.47, 46.93), (45.46, 45.84), (46.46, 44.76), (47.46, 43.67), (48.46, 42.58), (49.46, 41.49), (50.46, 40.41), (51.46, 39.33), (52.47, 38.25), (53.48, 37.17), (54.49, 36.10), (55.50, 35.04), (56.52, 33.99), (57.53, 32.94), (58.55, 31.91), (59.57, 30.88), (60.60, 29.87), (61.62, 28.86), (62.65, 27.88), (63.68, 26.90), (64.72, 25.94), (65.75, 25.00), (66.80, 24.07), (67.84, 23.16), (68.89, 22.27), (69.91, 21.43)],
            &[(51.27, 41.99), (51.21, 42.38), (51.03, 42.74), (50.75, 43.02), (50.39, 43.20), (50.00, 43.26), (49.61, 43.20), (49.25, 43.02), (48.97, 42.74), (48.79, 42.38), (48.73, 41.99), (48.73, 27.93), (48.73, 27.93), (48.79, 27.54), (48.97, 27.18), (49.25, 26.90), (49.61, 26.72), (50.00, 26.66), (50.39, 26.72), (50.75, 26.90), (51.03, 27.18), (51.21, 27.54), (51.27, 27.93), (51.27, 41.99)],
            &[(48.73, 58.01), (48.79, 57.62), (48.97, 57.26), (49.25, 56.98), (49.61, 56.80), (50.00, 56.74), (50.39, 56.80), (50.75, 56.98), (51.03, 57.26), (51.21, 57.62), (51.27, 58.01), (51.27, 72.07), (51.27, 72.07), (51.21, 72.46), (51.03, 72.82), (50.75, 73.10), (50.39, 73.28), (50.00, 73.34), (49.61, 73.28), (49.25, 73.10), (48.97, 72.82), (48.79, 72.46), (48.73, 72.07), (48.73, 58.01)],
            &[(41.99, 48.73), (42.38, 48.79), (42.74, 48.97), (43.02, 49.25), (43.20, 49.61), (43.26, 50.00), (43.20, 50.39), (43.02, 50.75), (42.74, 51.03), (42.38, 51.21), (41.99, 51.27), (27.93, 51.27), (27.93, 51.27), (27.54, 51.21), (27.18, 51.03), (26.90, 50.75), (26.72, 50.39), (26.66, 50.00), (26.72, 49.61), (26.90, 49.25), (27.18, 48.97), (27.54, 48.79), (27.93, 48.73), (41.99, 48.73)],
            &[(58.01, 51.27), (57.62, 51.21), (57.26, 51.03), (56.98, 50.75), (56.80, 50.39), (56.74, 50.00), (56.80, 49.61), (56.98, 49.25), (57.26, 48.97), (57.62, 48.79), (58.01, 48.73), (72.07, 48.73), (72.07, 48.73), (72.46, 48.79), (72.82, 48.97), (73.10, 49.25), (73.28, 49.61), (73.34, 50.00), (73.28, 50.39), (73.10, 50.75), (72.82, 51.03), (72.46, 51.21), (72.07, 51.27), (58.01, 51.27)],
            &[(27.44, 26.17), (27.40, 26.50), (27.27, 26.81), (27.07, 27.07), (26.81, 27.27), (26.50, 27.40), (26.17, 27.44), (25.84, 27.40), (25.54, 27.27), (25.27, 27.07), (25.07, 26.81), (24.95, 26.50), (24.90, 26.17), (24.95, 25.84), (25.07, 25.54), (25.27, 25.27), (25.54, 25.07), (25.84, 24.95), (26.17, 24.90), (26.50, 24.95), (26.81, 25.07), (27.07, 25.27), (27.27, 25.54), (27.40, 25.84)],
            &[(75.10, 73.83), (75.05, 74.16), (74.93, 74.46), (74.73, 74.73), (74.46, 74.93), (74.16, 75.05), (73.83, 75.10), (73.50, 75.05), (73.19, 74.93), (72.93, 74.73), (72.73, 74.46), (72.60, 74.16), (72.56, 73.83), (72.60, 73.50), (72.73, 73.19), (72.93, 72.93), (73.19, 72.73), (73.50, 72.60), (73.83, 72.56), (74.16, 72.60), (74.46, 72.73), (74.73, 72.93), (74.93, 73.19), (75.05, 73.50)],
            &[(75.10, 26.17), (75.05, 26.50), (74.93, 26.81), (74.73, 27.07), (74.46, 27.27), (74.16, 27.40), (73.83, 27.44), (73.50, 27.40), (73.19, 27.27), (72.93, 27.07), (72.73, 26.81), (72.60, 26.50), (72.56, 26.17), (72.60, 25.84), (72.73, 25.54), (72.93, 25.27), (73.19, 25.07), (73.50, 24.95), (73.83, 24.90), (74.16, 24.95), (74.46, 25.07), (74.73, 25.27), (74.93, 25.54), (75.05, 25.84)],
            &[(27.44, 73.83), (27.40, 74.16), (27.27, 74.46), (27.07, 74.73), (26.81, 74.93), (26.50, 75.05), (26.17, 75.10), (25.84, 75.05), (25.54, 74.93), (25.27, 74.73), (25.07, 74.46), (24.95, 74.16), (24.90, 73.83), (24.95, 73.50), (25.07, 73.19), (25.27, 72.93), (25.54, 72.73), (25.84, 72.60), (26.17, 72.56), (26.50, 72.60), (26.81, 72.73), (27.07, 72.93), (27.27, 73.19), (27.40, 73.50)],
            &[(42.19, 46.48), (42.27, 45.65), (42.51, 44.84), (42.91, 44.10), (43.45, 43.45), (44.10, 42.91), (44.84, 42.51), (45.65, 42.27), (46.48, 42.19), (53.52, 42.19), (54.35, 42.27), (55.16, 42.51), (55.90, 42.91), (56.55, 43.45), (57.09, 44.10), (57.49, 44.84), (57.73, 45.65), (57.81, 46.48), (57.81, 53.52), (57.73, 54.35), (57.49, 55.16), (57.09, 55.90), (56.55, 56.55), (55.90, 57.09), (55.16, 57.49), (54.35, 57.73), (53.52, 57.81), (46.48, 57.81), (45.65, 57.73), (44.84, 57.49), (44.10, 57.09), (43.45, 56.55), (42.91, 55.90), (42.51, 55.16), (42.27, 54.35), (42.19, 53.52)],];

    /// The small-size form (16-24 px): the arcs and the core, no thin bars.
    pub const SMALL: &[&[(f32, f32)]] = &[
            &[(22.00, 31.22), (20.65, 29.68), (19.84, 27.80), (19.64, 25.76), (20.09, 23.77), (21.13, 22.00), (22.66, 20.65), (24.54, 19.84), (26.58, 19.64), (28.58, 20.09), (30.34, 21.13), (31.36, 21.97), (32.41, 22.87), (33.46, 23.78), (34.51, 24.71), (35.55, 25.65), (36.58, 26.62), (37.62, 27.59), (38.65, 28.58), (39.68, 29.59), (40.70, 30.60), (41.73, 31.63), (42.75, 32.67), (43.76, 33.72), (44.78, 34.77), (45.79, 35.84), (46.80, 36.90), (47.81, 37.98), (48.82, 39.06), (49.83, 40.14), (50.83, 41.23), (51.83, 42.32), (52.83, 43.41), (53.83, 44.49), (54.83, 45.58), (55.82, 46.67), (56.81, 47.75), (57.80, 48.83), (58.79, 49.90), (59.77, 50.97), (60.76, 52.03), (61.74, 53.08), (62.72, 54.12), (63.70, 55.15), (64.67, 56.18), (65.64, 57.19), (66.61, 58.18), (67.58, 59.17), (68.54, 60.13), (69.50, 61.08), (70.46, 62.02), (71.41, 62.93), (72.36, 63.83), (73.30, 64.71), (74.25, 65.56), (75.18, 66.40), (76.11, 67.21), (77.04, 67.99), (78.00, 68.78), (78.00, 68.78), (79.35, 70.32), (80.16, 72.20), (80.36, 74.24), (79.91, 76.23), (78.87, 78.00), (77.34, 79.35), (75.46, 80.16), (73.42, 80.36), (71.42, 79.91), (69.66, 78.87), (68.64, 78.03), (67.59, 77.13), (66.54, 76.22), (65.49, 75.29), (64.45, 74.35), (63.42, 73.38), (62.38, 72.41), (61.35, 71.42), (60.32, 70.41), (59.30, 69.40), (58.27, 68.37), (57.25, 67.33), (56.24, 66.28), (55.22, 65.23), (54.21, 64.16), (53.20, 63.10), (52.19, 62.02), (51.18, 60.94), (50.17, 59.86), (49.17, 58.77), (48.17, 57.68), (47.17, 56.59), (46.17, 55.51), (45.17, 54.42), (44.18, 53.33), (43.19, 52.25), (42.20, 51.17), (41.21, 50.10), (40.23, 49.03), (39.24, 47.97), (38.26, 46.92), (37.28, 45.88), (36.30, 44.85), (35.33, 43.82), (34.36, 42.81), (33.39, 41.82), (32.42, 40.83), (31.46, 39.87), (30.50, 38.92), (29.54, 37.98), (28.59, 37.07), (27.64, 36.17), (26.70, 35.29), (25.75, 34.44), (24.82, 33.60), (23.89, 32.79), (22.96, 32.01), (22.00, 31.22)],
            &[(69.66, 21.13), (71.42, 20.09), (73.42, 19.64), (75.46, 19.84), (77.34, 20.65), (78.87, 22.00), (79.91, 23.77), (80.36, 25.76), (80.16, 27.80), (79.35, 29.68), (78.00, 31.22), (77.04, 32.01), (76.11, 32.79), (75.18, 33.60), (74.25, 34.44), (73.30, 35.29), (72.36, 36.17), (71.41, 37.07), (70.46, 37.98), (69.50, 38.92), (68.54, 39.87), (67.58, 40.83), (66.61, 41.82), (65.64, 42.81), (64.67, 43.82), (63.70, 44.85), (62.72, 45.88), (61.74, 46.92), (60.76, 47.97), (59.77, 49.03), (58.79, 50.10), (57.80, 51.17), (56.81, 52.25), (55.82, 53.33), (54.83, 54.42), (53.83, 55.51), (52.83, 56.59), (51.83, 57.68), (50.83, 58.77), (49.83, 59.86), (48.82, 60.94), (47.81, 62.02), (46.80, 63.10), (45.79, 64.16), (44.78, 65.23), (43.76, 66.28), (42.75, 67.33), (41.73, 68.37), (40.70, 69.40), (39.68, 70.41), (38.65, 71.42), (37.62, 72.41), (36.58, 73.38), (35.55, 74.35), (34.51, 75.29), (33.46, 76.22), (32.41, 77.13), (31.36, 78.03), (30.34, 78.87), (30.34, 78.87), (28.58, 79.91), (26.58, 80.36), (24.54, 80.16), (22.66, 79.35), (21.13, 78.00), (20.09, 76.23), (19.64, 74.24), (19.84, 72.20), (20.65, 70.32), (22.00, 68.78), (22.96, 67.99), (23.89, 67.21), (24.82, 66.40), (25.75, 65.56), (26.70, 64.71), (27.64, 63.83), (28.59, 62.93), (29.54, 62.02), (30.50, 61.08), (31.46, 60.13), (32.42, 59.17), (33.39, 58.18), (34.36, 57.19), (35.33, 56.18), (36.30, 55.15), (37.28, 54.12), (38.26, 53.08), (39.24, 52.03), (40.23, 50.97), (41.21, 49.90), (42.20, 48.83), (43.19, 47.75), (44.18, 46.67), (45.17, 45.58), (46.17, 44.49), (47.17, 43.41), (48.17, 42.32), (49.17, 41.23), (50.17, 40.14), (51.18, 39.06), (52.19, 37.98), (53.20, 36.90), (54.21, 35.84), (55.22, 34.77), (56.24, 33.72), (57.25, 32.67), (58.27, 31.63), (59.30, 30.60), (60.32, 29.59), (61.35, 28.58), (62.38, 27.59), (63.42, 26.62), (64.45, 25.65), (65.49, 24.71), (66.54, 23.78), (67.59, 22.87), (68.64, 21.97), (69.66, 21.13)],
            &[(42.19, 46.48), (42.27, 45.65), (42.51, 44.84), (42.91, 44.10), (43.45, 43.45), (44.10, 42.91), (44.84, 42.51), (45.65, 42.27), (46.48, 42.19), (53.52, 42.19), (54.35, 42.27), (55.16, 42.51), (55.90, 42.91), (56.55, 43.45), (57.09, 44.10), (57.49, 44.84), (57.73, 45.65), (57.81, 46.48), (57.81, 53.52), (57.73, 54.35), (57.49, 55.16), (57.09, 55.90), (56.55, 56.55), (55.90, 57.09), (55.16, 57.49), (54.35, 57.73), (53.52, 57.81), (46.48, 57.81), (45.65, 57.73), (44.84, 57.49), (44.10, 57.09), (43.45, 56.55), (42.91, 55.90), (42.51, 55.16), (42.27, 54.35), (42.19, 53.52)],];
}

/// Whether `p` is inside `outline` (even-odd).
fn contains(outline: &[(f32, f32)], p: (f32, f32)) -> bool {
    let mut inside = false;
    for i in 0..outline.len() {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
        }
    }
    inside
}

/// Twice the signed area (positive: clockwise on a y-down screen).
#[allow(dead_code)]
fn signed_area(points: &[(f32, f32)]) -> f32 {
    let n = points.len();
    (0..n).map(|i| {
        let (a, b) = (points[i], points[(i + 1) % n]);
        a.0 * b.1 - b.0 * a.1
    }).sum()
}

/// The outlines for a raster of `size` pixels, and the colour of each.
fn shape(size: usize) -> (&'static [&'static [(f32, f32)]], Vec<[f32; 3]>) {
    let (list, colours): (&'static [&'static [(f32, f32)]], Vec<[f32; 3]>) = if size >= KNOCKOUT_FROM {
        let mut c = vec![ARC_LIGHT, ARC_DARK];
        c.extend(std::iter::repeat(BAR).take(8));
        c.push(CORE);
        (outlines::FULL, c)
    } else {
        (outlines::SMALL, vec![ARC_LIGHT, ARC_DARK, CORE])
    };
    (list, colours)
}

/// Rasterizes the official outlines into straight-alpha RGBA, `size`x`size`.
/// `one_colour` draws every outline in `ink` (the tray's single-colour glyph);
/// otherwise the arcs use their blue gradient and the bars, dots and core
/// their cyan, as in the SVG.
fn rasterize(size: usize, one_colour: Option<[u8; 3]>) -> Vec<u8> {
    let (list, colours) = shape(size);
    let unit = 100.0 / size as f32;
    let mut out = vec![0u8; size * size * 4];
    for py in 0..size {
        for px in 0..size {
            let mut rgb = [0f32; 3];
            let mut covered = 0usize;
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) * unit;
                    let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) * unit;
                    let mut paint: Option<[f32; 3]> = None;
                    for (i, outline) in list.iter().enumerate() {
                        if contains(outline, (x, y)) {
                            paint = Some(match one_colour {
                                Some(ink) => [ink[0] as f32, ink[1] as f32, ink[2] as f32],
                                None if size >= KNOCKOUT_FROM && i < 2 => {
                                    // The gradient runs down the diagonal.
                                    let t = ((x + y) / 200.0).clamp(0.0, 1.0);
                                    [ARC_LIGHT[0] + (ARC_DARK[0] - ARC_LIGHT[0]) * t,
                                     ARC_LIGHT[1] + (ARC_DARK[1] - ARC_LIGHT[1]) * t,
                                     ARC_LIGHT[2] + (ARC_DARK[2] - ARC_LIGHT[2]) * t]
                                }
                                None => colours[i],
                            });
                            break;
                        }
                    }
                    if let Some(p) = paint {
                        covered += 1;
                        for c in 0..3 { rgb[c] += p[c]; }
                    }
                }
            }
            if covered == 0 { continue; }
            let i = (py * size + px) * 4;
            for c in 0..3 { out[i + c] = (rgb[c] / covered as f32).round() as u8; }
            out[i + 3] = ((covered as f32 / (SS * SS) as f32) * 255.0).round() as u8;
        }
    }
    out
}

/// Renders the mark as straight-alpha RGBA, row by row, `size`x`size`.
pub fn render(size: usize) -> Vec<u8> { rasterize(size, None) }

/// The mark in one colour, for the Windows tray and the macOS menu bar.
#[allow(dead_code)]
pub fn render_glyph(size: usize, color: [u8; 3]) -> Vec<u8> { rasterize(size, Some(color)) }

/// The red of an unread badge.
const BADGE_RED: [u8; 3] = [0xE5, 0x39, 0x35];

/// Draws the unread dot in the top right corner of straight-alpha RGBA,
/// `size`x`size`: a red disc over what's there, its edge smoothed.
#[allow(dead_code)]
pub fn draw_badge_dot(rgba: &mut [u8], size: usize) {
    let radius = size as f32 * 0.22;
    let edge = radius + size as f32 * 0.04;
    fill_disc(rgba, size, (size as f32 - edge, edge), radius, BADGE_RED);
}

/// Marks the icon while a phone views this PC: a red disc in a white ring.
#[allow(dead_code)]
pub fn draw_live_mark(rgba: &mut [u8], size: usize) {
    let radius = size as f32 * 0.28;
    let centre = (size as f32 - radius, size as f32 - radius);
    fill_disc(rgba, size, centre, radius, [0xFF; 3]);
    fill_disc(rgba, size, centre, radius * 0.7, BADGE_RED);
}

/// A small red dot in the middle of a `size`x`size` icon (Windows taskbar badge).
#[allow(dead_code)]
pub fn badge_disc(size: usize) -> Vec<u8> {
    let mut rgba = vec![0u8; size * size * 4];
    fill_disc(&mut rgba, size, (size as f32 / 2.0, size as f32 / 2.0), size as f32 * 0.27, BADGE_RED);
    rgba
}

/// Paints a disc of `colour` at `centre` (pixels from the top left) over straight-alpha RGBA.
fn fill_disc(rgba: &mut [u8], size: usize, centre: (f32, f32), radius: f32, colour: [u8; 3]) {
    debug_assert_eq!(rgba.len(), size * size * 4);
    for py in 0..size {
        for px in 0..size {
            let (dx, dy) = (px as f32 + 0.5 - centre.0, py as f32 + 0.5 - centre.1);
            let cover = (radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            if cover == 0.0 { continue; }
            let i = (py * size + px) * 4;
            let below = f32::from(rgba[i + 3]) / 255.0;
            let alpha = cover + below * (1.0 - cover);
            for (channel, over) in rgba[i..i + 3].iter_mut().zip(colour) {
                let mixed = (f32::from(over) * cover + f32::from(*channel) * below * (1.0 - cover)) / alpha;
                *channel = mixed.round() as u8;
            }
            rgba[i + 3] = (alpha * 255.0).round() as u8;
        }
    }
}

/// The one-colour glyph as closed outlines in the 100x100 grid (y down), for
/// vector uses: the Linux symbolic icon and the app's own mark (`cargo xtask
/// icons` writes both). `large` picks the full-detail form.
#[allow(dead_code)]
pub fn glyph_outlines(large: bool) -> Vec<Vec<(f32, f32)>> {
    let src = if large { outlines::FULL } else { outlines::SMALL };
    src.iter().map(|o| o.to_vec()).collect()
}

/// The outlines as SVG path data, scaled from the 100-unit grid to `grid` units.
#[allow(dead_code)]
pub fn svg_path(outlines: &[Vec<(f32, f32)>], grid: f32) -> String {
    let scale = grid / 100.0;
    let mut d = String::new();
    for outline in outlines {
        for (i, p) in outline.iter().enumerate() {
            let command = if i == 0 { "M" } else { "L" };
            d.push_str(&format!("{command}{} {}", number(p.0 * scale), number(p.1 * scale)));
        }
        d.push('Z');
    }
    d
}

/// A coordinate with at most two decimals and no trailing zeros.
fn number(v: f32) -> String {
    let text = format!("{v:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".to_owned() } else { text.to_owned() }
}

/// The Linux symbolic icon: the small form, as a fill panels recolor.
#[allow(dead_code)]
pub fn symbolic_svg() -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 100 100\">\n\
         \x20 <style type=\"text/css\" id=\"current-color-scheme\">.ColorScheme-Text {{ color: #bebebe; }}</style>\n\
         \x20 <path class=\"ColorScheme-Text\" fill=\"currentColor\" d=\"{}\"/>\n\
         </svg>\n",
        svg_path(&glyph_outlines(false), 100.0)
    )
}

/// The mark as a PNG at `size` (zlib-compressed RGBA).
#[allow(dead_code)]
pub fn render_png(size: usize) -> Vec<u8> { encode_png(&render(size), size) }

/// Straight-alpha RGBA rows as a PNG.
#[allow(dead_code)]
pub fn encode_png(rgba: &[u8], size: usize) -> Vec<u8> {
    let side = u32::try_from(size).expect("an icon size");
    let mut raw = Vec::with_capacity((size * 4 + 1) * size);
    for row in rgba.chunks_exact(size * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&side.to_be_bytes());
    ihdr.extend_from_slice(&side.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, data) in [
        (b"IHDR", ihdr),
        (b"IDAT", compress_to_vec_zlib(&raw, 9)),
        (b"IEND", Vec::new()),
    ] {
        let len = u32::try_from(data.len()).expect("a PNG chunk");
        png.extend_from_slice(&len.to_be_bytes());
        png.extend_from_slice(kind);
        png.extend_from_slice(&data);
        let crc = crc32(&png[png.len() - data.len() - 4..]);
        png.extend_from_slice(&crc.to_be_bytes());
    }
    png
}

/// CRC-32 of a PNG chunk's type and data.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(img: &[u8], size: usize, x: usize, y: usize) -> [u8; 4] {
        let i = (y * size + x) * 4;
        [img[i], img[i + 1], img[i + 2], img[i + 3]]
    }

    #[test]
    fn the_unread_dot_is_red_in_the_top_right_and_leaves_the_rest() {
        let size = 32;
        let mut img = vec![0u8; size * size * 4];
        draw_badge_dot(&mut img, size);
        assert_eq!(pixel(&img, size, 25, 6), [0xE5, 0x39, 0x35, 255], "the dot's middle");
        assert_eq!(pixel(&img, size, 2, 2)[3], 0, "top left");
        assert_eq!(pixel(&img, size, 16, 28)[3], 0, "bottom");
    }

    #[test]
    fn the_mark_has_a_cyan_core_and_transparent_corners() {
        for size in [16, 32, 64, 128] {
            let img = render(size);
            assert_eq!(img.len(), size * size * 4);
            assert_eq!(pixel(&img, size, 0, 0)[3], 0, "corner at {size}");
            let c = size / 2;
            let core = pixel(&img, size, c, c);
            assert_eq!(core[3], 255, "opaque core at {size}");
            assert!(core[1] > core[0] && core[2] > core[0], "cyan core at {size}: {core:?}");
        }
    }

    #[test]
    fn the_glyph_is_one_colour_on_nothing() {
        for size in [16, 20, 24, 32] {
            let img = render_glyph(size, [255, 255, 255]);
            assert_eq!(pixel(&img, size, 0, 0)[3], 0, "corner at {size}");
            let c = size / 2;
            assert_eq!(pixel(&img, size, c, c), [255, 255, 255, 255], "core at {size}");
            assert!(img.chunks(4).all(|p| p[3] == 0 || p[..3] == [255, 255, 255]));
        }
    }

    #[test]
    fn the_outlines_cover_what_the_raster_glyph_fills() {
        for (large, size) in [(false, 24), (true, 64)] {
            let outlines = glyph_outlines(large);
            assert_eq!(outlines.len(), if large { 11 } else { 3 });
            assert!(outlines.iter().all(|o| signed_area(o) > 0.0), "one winding");
            let img = render_glyph(size, [255, 255, 255]);
            let unit = 100.0 / size as f32;
            for y in 0..size {
                for x in 0..size {
                    let p = ((x as f32 + 0.5) * unit, (y as f32 + 0.5) * unit);
                    let filled = outlines.iter().any(|o| contains(o, p));
                    let alpha = pixel(&img, size, x, y)[3];
                    if alpha == 255 { assert!(filled, "({x}, {y}) at {size}: raster ink, no outline"); }
                }
            }
        }
    }

    #[test]
    fn the_symbolic_icon_is_a_recolourable_fill() {
        let svg = symbolic_svg();
        assert!(svg.contains("ColorScheme-Text") && svg.contains("#bebebe") && svg.contains("currentColor"));
        assert!(!svg.contains("stroke"));
        assert_eq!(svg.matches('Z').count(), 3);
        let checked_in = include_str!("../../packaging/linux/nexuslink-symbolic.svg");
        assert_eq!(checked_in.replace("\r\n", "\n"), svg, "run `cargo xtask icons`");
    }

    #[test]
    fn the_png_holds_the_rendered_pixels() {
        let size = 48;
        let png = render_png(size);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let mut at = 8;
        let mut data = Vec::new();
        while at < png.len() {
            let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let body = &png[at + 4..at + 8 + len];
            let crc = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().unwrap());
            assert_eq!(crc32(body), crc);
            if &body[..4] == b"IDAT" { data.extend_from_slice(&body[4..]); }
            at += 12 + len;
        }
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&data).unwrap();
        let rgba = render(size);
        assert_eq!(raw.len(), (size * 4 + 1) * size);
        for (row, pixels) in raw.chunks(size * 4 + 1).zip(rgba.chunks(size * 4)) {
            assert_eq!(row[0], 0);
            assert_eq!(&row[1..], pixels);
        }
    }

    #[test]
    fn renders_every_tray_size() {
        for size in [16, 20, 24, 32, 48, 64, 256] {
            let img = render(size);
            assert!(img.chunks(4).any(|p| p[3] == 255), "{size}px has an opaque core");
        }
    }
}
