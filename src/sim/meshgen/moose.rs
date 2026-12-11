//! The Glowmoose.

use super::*;

// ---------------------------------------------------------------------------
// The Glowmoose
// ---------------------------------------------------------------------------

/// Near-black, frost-matted fur over the back; a dirty grey-brown belly.
const MOOSE_FUR_TOP: [f32; 4] = [0.045, 0.045, 0.05, 1.0];
const MOOSE_FUR_BELLY: [f32; 4] = [0.13, 0.12, 0.115, 1.0];
/// Raw, rotting flesh where the hide has sloughed off, and bare bone.
const FLESH: [f32; 4] = [0.36, 0.2, 0.2, 1.0];
const FLESH_DARK: [f32; 4] = [0.12, 0.05, 0.05, 1.0];
const BONE: [f32; 4] = [0.82, 0.78, 0.64, 1.0];

/// Dark top, paler belly, snow dusted along the back.
fn shade_moose(m: &mut MeshData) {
    for i in 0..m.positions.len() {
        let (n, p) = (m.normals[i], m.positions[i]);
        let belly = smoothstep(0.2, -0.8, n[1]);
        let mut c = lerp4(MOOSE_FUR_TOP, MOOSE_FUR_BELLY, belly);
        // Pale "stockings" on the lower legs.
        if p[1] < 0.8 {
            c = lerp4(c, [0.24, 0.22, 0.2, 1.0], smoothstep(0.8, 0.3, p[1]) * 0.7);
        }
        // Frost matted into the coat in clumps, and snow along the back.
        let clumps = smoothstep(0.25, 0.6, wobble(5.0, p[0] * 9.0 + p[2] * 6.0, p[1] * 8.0)) * smoothstep(-0.2, 0.5, n[1]);
        c = lerp4(c, [0.42, 0.45, 0.5, 1.0], clumps * 0.3);
        let dust = smoothstep(0.65, 0.95, n[1]) * smoothstep(1.4, 1.8, p[1]) * (0.5 + 0.5 * wobble(3.0, p[0] * 5.0, p[2] * 4.0));
        c = lerp4(c, SNOW, dust.clamp(0.0, 0.8));
        m.colors[i] = c;
    }
}

/// Barrel body with a shoulder hump, facing +Z, feet at y = 0 (shoulder ~1.7 m).
pub fn moose_body() -> MeshData {
    let s = 2.4;
    let mut m = loft_z(
        &[
            sec(-1.2, 1.5, 0.28, 0.36, s),
            sec(-0.98, 1.52, 0.44, 0.52, s),
            sec(-0.4, 1.5, 0.5, 0.58, s),
            sec(0.2, 1.56, 0.52, 0.64, s),
            sec(0.7, 1.68, 0.47, 0.67, s),
            sec(1.05, 1.72, 0.36, 0.52, s),
            sec(1.2, 1.74, 0.24, 0.34, s),
        ],
        18,
        1.0,
    );
    shade_moose(&mut m);
    m.append(&moose_wound(-1.0, 0.05, 0.0));
    m.append(&moose_wound(1.0, -0.55, 0.35));
    m
}

/// Where the hide has rotted off one flank (`side` -1 left, +1 right),
/// centred `z` along the body: a raw, dark-edged patch of flesh with the ribs
/// standing out of it. `lift` moves it up the flank.
fn moose_wound(side: f32, z: f32, lift: f32) -> MeshData {
    let mut m = MeshData::default();
    // The body's half-width and centre here (see the sections above).
    let (rx, yc, ry) = (0.52, 1.55, 0.62);
    let at = |th: f32, dz: f32, out: f32| -> V3 { [side * (rx * th.cos() + out), yc + ry * th.sin(), z + dz] };
    // The open patch: a flattened blob lying on the flank, raw in the middle
    // and darker round the edge.
    let c0 = at(lift * 0.6, 0.0, -0.02);
    let mut patch = blob(1.0, 1.0, 0.25, 77 + (side > 0.0) as u64, 1.0).scaled([0.08, 0.3, 0.34]);
    for i in 0..patch.positions.len() {
        let q = patch.positions[i];
        let r = ((q[1] / 0.3).powi(2) + (q[2] / 0.34).powi(2)).sqrt();
        patch.colors[i] = lerp4(FLESH, FLESH_DARK, smoothstep(0.4, 0.95, r));
    }
    m.append(&patch.translated(c0));
    // Ribs: bare bone curving round the body under the hide, four of them.
    for k in 0..4 {
        let dz = -0.21 + 0.14 * k as f32;
        let span = 0.42 - 0.08 * (k as f32 - 1.5).abs();
        let rib: Vec<V3> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                at(lift * 0.6 + (t - 0.5) * span * 1.6, dz + 0.015 * (t - 0.5), 0.045)
            })
            .collect();
        m.append(&tube(&rib, 0.026, 6).tinted(BONE));
    }
    m
}

/// Neck, long head, bulbous nose and the hanging "bell" under the chin.
pub fn moose_head() -> MeshData {
    let s = 2.3;
    let mut m = loft_z(
        &[
            sec(1.0, 1.72, 0.3, 0.4, s),
            sec(1.35, 1.86, 0.21, 0.3, s),
            sec(1.65, 1.82, 0.18, 0.25, s),
            sec(2.0, 1.72, 0.19, 0.25, s),
            sec(2.4, 1.56, 0.13, 0.18, s),
            sec(2.62, 1.49, 0.16, 0.2, s),
            sec(2.72, 1.48, 0.06, 0.09, s),
        ],
        14,
        1.0,
    );
    m.append(&blob(0.12, 1.6, 0.1, 17, 1.0).scaled([0.7, 1.0, 0.7]).translated([0.0, 1.4, 1.95]));
    for x in [-0.13f32, 0.13] {
        m.append(&lathe(&[(0.05, 0.0), (0.03, 0.09), (0.0, 0.2)], 6, 1.0, false, false).scaled([1.0, 1.0, 0.5]).rotated_z(-x.signum() * 0.9).translated([x, 1.93, 1.8]));
    }
    shade_moose(&mut m);
    m
}

/// A long hanging leg from the hip pivot (y = 0) down to the hoof (y = -1.1).
pub fn moose_leg() -> MeshData {
    let mut m = lathe(
        &[(0.06, -1.1), (0.05, -1.0), (0.045, -0.9), (0.055, -0.5), (0.1, -0.2), (0.15, 0.0), (0.12, 0.08)],
        10,
        1.0,
        true,
        true,
    );
    // Dark split hooves.
    for i in 0..m.positions.len() {
        if m.positions[i][1] < -1.0 {
            m.colors[i] = [0.05, 0.04, 0.04, 1.0];
        } else {
            m.colors[i] = lerp4(MOOSE_FUR_TOP, [0.24, 0.22, 0.2, 1.0], smoothstep(-0.2, -0.9, m.positions[i][1]) * 0.8);
        }
    }
    // Bony growths bursting out at the knee and down the shin, ringed with raw flesh.
    for (k, (y, x, z, r)) in [(-0.42f32, 0.05f32, 0.04f32, 0.07f32), (-0.36, -0.06, 0.03, 0.05), (-0.62, 0.03, -0.03, 0.045)].into_iter().enumerate() {
        let mut knob = blob(r, 0.85, 0.35, 200 + k as u64, 1.0);
        for c in knob.colors.iter_mut() {
            *c = BONE;
        }
        m.append(&knob.translated([x, y, z]));
        m.append(&blob(r * 1.25, 0.6, 0.3, 210 + k as u64, 1.0).translated([x * 0.6, y - r * 0.4, z * 0.6]).tinted(FLESH));
    }
    m
}

/// One palmate antler for `side` (-1 left, +1 right): a beam, a broad palm
/// and five tines. Returns the mesh and the points where the tines end, which
/// get glowing tips.
pub fn moose_antler(side: f32) -> (MeshData, Vec<V3>) {
    let mut m = MeshData::default();
    let beam = [[side * 0.1, 1.95, 1.85], [side * 0.5, 2.12, 1.82], [side * 0.85, 2.28, 1.86]];
    m.append(&tube(&beam, 0.045, 7));
    // The palm: a flattened, slightly cupped plate.
    let palm = blob(1.0, 0.05, 0.1, 29, 1.0).scaled([0.5, 0.05, 0.42]).rotated_z(side * 0.25).translated([side * 1.1, 2.38, 1.88]);
    m.append(&palm);
    let mut tips = Vec::new();
    for k in 0..5 {
        let f = k as f32 / 4.0;
        let start = [side * (0.85 + 0.55 * f), 2.35 + 0.02 * k as f32, 1.5 + 0.38 * (1.0 - (2.0 * f - 1.0).abs()) * 0.0 + 0.19 * k as f32];
        let end = [start[0] + side * (0.12 + 0.1 * f), start[1] + 0.35 + 0.12 * (1.0 - f), start[2] + 0.28 + 0.05 * k as f32];
        m.append(&tube(&[start, end], 0.03, 6));
        tips.push(end);
    }
    // A brow tine pointing forward from the base.
    let brow_end = [side * 0.35, 2.25, 2.25];
    m.append(&tube(&[[side * 0.3, 2.08, 1.9], brow_end], 0.035, 6));
    tips.push(brow_end);
    for i in 0..m.colors.len() {
        m.colors[i] = [0.82, 0.76, 0.64, 1.0];
    }
    (m, tips)
}

/// The glowing part of an antler for `side`: the outer two-thirds of every
/// tine and a few patches on the palm, sheathed just over the bone (drawn
/// with the glowing material). Matches [`moose_antler`] tine for tine.
pub fn moose_antler_glow(side: f32) -> MeshData {
    let mut m = MeshData::default();
    for k in 0..5 {
        let f = k as f32 / 4.0;
        let start = [side * (0.85 + 0.55 * f), 2.35 + 0.02 * k as f32, 1.5 + 0.19 * k as f32];
        let end = [start[0] + side * (0.12 + 0.1 * f), start[1] + 0.35 + 0.12 * (1.0 - f), start[2] + 0.28 + 0.05 * k as f32];
        let from = lerp3(start, end, 0.35);
        // Tapering to a point just past the bone's tip.
        let path: Vec<V3> = (0..=4).map(|i| lerp3(from, end, i as f32 / 4.0)).collect();
        let mut sheath = tube(&path, 0.034, 6);
        let n = path.len();
        for (i, p) in sheath.positions.iter_mut().enumerate() {
            let ring = i / 6;
            let t = ring as f32 / (n - 1) as f32;
            let c = path[ring];
            let k = 1.0 - 0.6 * t;
            *p = add(c, scale(sub(*p, c), k));
        }
        m.append(&sheath);
    }
    let brow = [[side * 0.31, 2.13, 2.0], [side * 0.35, 2.25, 2.25]];
    m.append(&tube(&brow, 0.038, 6));
    // Glowing patches seeping through the palm.
    for (k, (dx, dz, r)) in [(0.0f32, 0.0f32, 0.12f32), (0.2, 0.12, 0.08), (-0.15, -0.1, 0.07)].into_iter().enumerate() {
        m.append(&blob(1.0, 1.0, 0.2, 300 + k as u64, 1.0).scaled([r, 0.03, r * 0.85]).rotated_z(side * 0.25).translated([side * (1.1 + dx), 2.395, 1.88 + dz]));
    }
    m
}
