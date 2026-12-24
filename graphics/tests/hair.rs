use formwright_engine::{Appearance, Command, Editor, Morph};
use formwright_geometry::{Part, character_glb, character_scene};
fn hair(parts: &[Part]) -> &Part {
    parts
        .iter()
        .find(|p| p.material.name == "Original sculpted hair")
        .expect("hair primitive")
}
#[test]
fn all_hair_presets_produce_distinct_original_valid_scalp_meshes() {
    let mut editor = Editor::default();
    let mut colors = Vec::new();
    let mut meshes = Vec::new();
    for style in 0..Appearance::Hair.count() {
        editor
            .apply(Command::SetAppearance(Appearance::Hair, style))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let p = hair(&scene.parts);
        colors.push(p.material.color);
        assert!(p.mesh.indices.len() > 300);
        assert_eq!(p.mesh.positions.len(), p.mesh.normals.len());
        assert_eq!(p.mesh.positions.len(), p.mesh.uvs.len());
        assert!(p.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        assert!(
            p.mesh
                .normals
                .iter()
                .all(|n| (n.iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 1e-3)
        );
        assert!(
            p.mesh
                .indices
                .iter()
                .all(|&i| (i as usize) < p.mesh.positions.len())
        );
        assert!(p.mesh.positions.iter().all(|v| v[1] > 1.55));
        let left = p
            .mesh
            .positions
            .iter()
            .map(|v| v[0])
            .fold(f32::INFINITY, f32::min);
        let right = p
            .mesh
            .positions
            .iter()
            .map(|v| v[0])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(left < -0.05 && right > 0.05);
        meshes.push(p.mesh.positions.clone());
        assert!(character_glb(editor.character()).unwrap().len() > 750_000);
    }
    assert!(colors.windows(2).all(|x| x[0] != x[1]));
    assert!(meshes.windows(2).all(|x| x[0] != x[1]));
}
#[test]
fn scalp_stays_on_morphed_head_and_preserves_preset_topology() {
    let mut editor = Editor::default();
    editor
        .apply(Command::SetAppearance(Appearance::Hair, 2))
        .unwrap();
    let neutral = character_scene(editor.character()).unwrap();
    let base = hair(&neutral.parts);
    for value in [-1000, 1000] {
        for m in Morph::ALL {
            editor.apply(Command::SetMorph(m, value)).unwrap();
        }
        let scene = character_scene(editor.character()).unwrap();
        let p = hair(&scene.parts);
        assert_eq!(p.mesh.indices, base.mesh.indices);
        assert_ne!(p.mesh.positions, base.mesh.positions);
        let skin = scene
            .parts
            .iter()
            .find(|p| p.material.name == "Skin palette")
            .unwrap();
        let top = |part: &Part| {
            part.mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(top(p) > top(skin));
        for q in &p.mesh.positions {
            let nearest = skin
                .mesh
                .positions
                .iter()
                .map(|v| q.iter().zip(v).map(|(a, b)| (a - b) * (a - b)).sum::<f32>())
                .fold(f32::INFINITY, f32::min);
            assert!(
                nearest < 0.001,
                "hair detached from morphed scalp: {nearest}"
            );
        }
    }
}

#[test]
fn hairline_clips_the_atlas_at_interpolated_edges_and_clears_ear_rim() {
    let mut editor = Editor::default();
    for style in 0..Appearance::Hair.count() {
        editor
            .apply(Command::SetAppearance(Appearance::Hair, style))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let hair = hair(&scene.parts);
        // The clipped shell must not introduce degenerate triangles or
        // retain vertices that are no longer referenced after clipping.
        let mut used = vec![false; hair.mesh.positions.len()];
        for t in hair.mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| i as usize);
            assert!(a != b && b != c && c != a);
            for i in [a, b, c] {
                used[i] = true;
            }
            let [p, q, r] = [a, b, c].map(|i| hair.mesh.positions[i]);
            let u = std::array::from_fn::<_, 3, _>(|i| q[i] - p[i]);
            let v = std::array::from_fn::<_, 3, _>(|i| r[i] - p[i]);
            let area = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            assert!(area.iter().map(|v| v * v).sum::<f32>() > 1e-26);
        }
        assert!(used.into_iter().all(|x| x));
        let interpolated = hair
            .mesh
            .uvs
            .iter()
            .filter(|uv| {
                let v = uv[1] * 72.;
                (v - v.round()).abs() > 0.001
            })
            .count();
        assert!(
            interpolated > 20,
            "style {style} uses only uncut grid rows: {interpolated}"
        );
        if style < 5 {
            assert!(
                hair.mesh
                    .positions
                    .iter()
                    .all(|p| !(p[0].abs() > 0.075 && (p[2] + 0.015).abs() < 0.012 && p[1] < 1.684)),
                "style {style} covers the ear rim"
            );
        }
    }
}

#[test]
fn authored_hair_tint_is_varied_bounded_seamless_and_exported() {
    let scene = character_scene(&formwright_engine::Character::default()).unwrap();
    let hair = hair(&scene.parts);
    let tint: Vec<_> = hair
        .mesh
        .uvs
        .iter()
        .map(|uv| hair.material.vertex_tint(*uv))
        .collect();
    assert!(
        tint.iter()
            .all(|v| v[3] == 255 && v[..3].iter().all(|&t| t >= 165))
    );
    assert!(tint.iter().any(|t| t[0] < 190));
    assert!(tint.iter().any(|t| t[0] > 240));
    for v in [0., 0.7, 1.] {
        assert_eq!(
            hair.material.vertex_tint([0., v]),
            hair.material.vertex_tint([1., v])
        );
    }
    assert_eq!(scene.parts[0].material.vertex_tint([0.4, 0.7]), [255; 4]);
    let glb = character_glb(&formwright_engine::Character::default()).unwrap();
    let n = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&glb[20..20 + n]).unwrap();
    assert!(json.contains("\"COLOR_0\"") && json.contains("\"normalized\":true"));
}

#[test]
fn short_hair_reveals_forehead_and_has_receding_temples() {
    let scene = character_scene(&formwright_engine::Character::default()).unwrap();
    let part = hair(&scene.parts);
    let rim = |x: f32| {
        part.mesh
            .positions
            .iter()
            .filter(|p| (p[0] - x).abs() < 0.006 && p[2] > 0.045)
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min)
    };
    let center = rim(0.0);
    // Keep the receding temples shallow and continuous, not two peaks
    // rising above the center of the forehead like deep scallops.
    for i in -11..=11 {
        let x = i as f32 * 0.005;
        assert!(
            rim(x) <= center + 0.012,
            "frontal rim peak at {x}: {}",
            rim(x)
        );
    }
    assert!(
        (1.711..1.742).contains(&center),
        "forehead rim too low or high: {center}"
    );
    for x in [-0.055, 0.055] {
        let side = rim(x);
        eprintln!(
            "temple {x}: {side}, center {center}, rise {}",
            side - center
        );
        assert!(
            side.is_finite() && side > center + 0.001,
            "temple {x}: {side}, center {center}"
        );
    }
}

#[test]
fn override_color_preserves_all_sculpted_geometry_and_follows_style_independently() {
    let mut editor = Editor::default();
    let original = character_scene(editor.character()).unwrap();
    let old_hair = hair(&original.parts);
    for color in 1..Appearance::HairColor.count() {
        editor
            .apply(Command::SetAppearance(Appearance::HairColor, color))
            .unwrap();
        let recolored = character_scene(editor.character()).unwrap();
        let new_hair = hair(&recolored.parts);
        assert_eq!(old_hair.mesh.positions, new_hair.mesh.positions);
        assert_eq!(old_hair.mesh.normals, new_hair.mesh.normals);
        assert_eq!(old_hair.mesh.indices, new_hair.mesh.indices);
        assert_eq!(old_hair.mesh.uvs, new_hair.mesh.uvs);
        let brow = recolored
            .parts
            .iter()
            .find(|p| p.material.name == "Eyebrows")
            .unwrap();
        assert_eq!(
            brow.material.color,
            new_hair.material.color.map(|v| v * 0.68)
        );
        if color == 4 {
            assert!(new_hair.material.color[0] > 0.5);
        }
    }
    let silver = hair(&character_scene(editor.character()).unwrap().parts)
        .material
        .color;
    editor
        .apply(Command::SetAppearance(Appearance::Hair, 1))
        .unwrap();
    let swept = character_scene(editor.character()).unwrap();
    assert_eq!(hair(&swept.parts).material.color, silver);
    assert_ne!(hair(&swept.parts).mesh.positions, old_hair.mesh.positions);
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 0))
        .unwrap();
    let automatic = character_scene(editor.character()).unwrap();
    assert_ne!(hair(&automatic.parts).material.color, silver);
}

#[test]
fn clipped_hairline_has_close_clearance_to_the_actual_scalp() {
    use std::collections::BTreeSet;
    let mut editor = Editor::default();
    for style in 0..5 {
        editor
            .apply(Command::SetAppearance(Appearance::Hair, style))
            .unwrap();
        let skin = formwright_geometry::standing_body(editor.character());
        let scene = character_scene(editor.character()).unwrap();
        let cap = &hair(&scene.parts).mesh;
        let mut edges = BTreeSet::new();
        for t in skin.indices.as_chunks::<3>().0 {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (a, b) = (a.min(b) as usize, a.max(b) as usize);
                if skin.positions[a][1] > 1.52 && skin.positions[b][1] > 1.52 {
                    edges.insert((a, b));
                }
            }
        }
        let mut gaps = Vec::new();
        for (&uv, &p) in cap.uvs.iter().zip(&cap.positions) {
            if (uv[0] * 96. - (uv[0] * 96.).round()).abs() < 0.001
                && (uv[1] * 72. - (uv[1] * 72.).round()).abs() < 0.001
            {
                continue;
            }
            let mut best = f32::INFINITY;
            for &(a, b) in &edges {
                let u = skin.uvs[a];
                let v = skin.uvs[b];
                let d = [v[0] - u[0], v[1] - u[1]];
                let denom = d[0] * d[0] + d[1] * d[1];
                if denom < 1e-12 {
                    continue;
                }
                let t = ((uv[0] - u[0]) * d[0] + (uv[1] - u[1]) * d[1]) / denom;
                if !(0.0..=1.0).contains(&t) {
                    continue;
                }
                if (uv[0] - u[0] - d[0] * t).abs() > 2e-6 || (uv[1] - u[1] - d[1] * t).abs() > 2e-6
                {
                    continue;
                }
                let gap = (0..3)
                    .map(|j| {
                        let q = skin.positions[a][j]
                            + t * (skin.positions[b][j] - skin.positions[a][j]);
                        (p[j] - q).powi(2)
                    })
                    .sum::<f32>()
                    .sqrt();
                best = best.min(gap);
            }
            if best.is_finite() && best < 0.015 {
                gaps.push(best);
            }
        }
        gaps.sort_by(f32::total_cmp);
        assert!(
            gaps.len() > 40,
            "style {style} boundary sample count {}",
            gaps.len()
        );
        let p10 = gaps[gaps.len() / 10];
        let p90 = gaps[gaps.len() * 9 / 10];
        println!(
            "style {style}: {} edge samples p10={p10:.6}m p90={p90:.6}m",
            gaps.len()
        );
        assert!(
            p10 > 0.0004 && p90 < 0.0015,
            "style {style} boundary clearance p10 {p10} p90 {p90}"
        );
    }
}

#[test]
fn swept_hair_has_a_shallow_mirrored_crown_part() {
    use std::collections::BTreeMap;
    let mut editor = Editor::default();
    for (style, sign) in [(1, -1.), (2, 1.)] {
        editor
            .apply(Command::SetAppearance(Appearance::Hair, style))
            .unwrap();
        let scalp = formwright_geometry::standing_body(editor.character());
        let scene = character_scene(editor.character()).unwrap();
        let cap = &hair(&scene.parts).mesh;
        let atlas = scalp
            .uvs
            .iter()
            .zip(&scalp.positions)
            .filter(|(_, p)| (1.74..1.78).contains(&p[1]))
            .map(|(uv, p)| (uv.map(f32::to_bits), *p))
            .collect::<BTreeMap<_, _>>();
        let mut part = Vec::new();
        let mut adjacent = Vec::new();
        for (uv, p) in cap.uvs.iter().zip(&cap.positions) {
            if let Some(q) = atlas.get(&uv.map(f32::to_bits)) {
                if !(-0.045..0.055).contains(&q[2]) {
                    continue;
                }
                let line = sign * (0.026 + 0.12 * (q[2] - 0.02));
                let distance = (q[0] - line).abs();
                let gap = p
                    .iter()
                    .zip(q)
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f32>()
                    .sqrt();
                if distance < 0.0055 {
                    part.push(gap);
                } else if (0.012..0.020).contains(&distance) {
                    adjacent.push(gap);
                }
            }
        }
        assert!(part.len() > 10 && adjacent.len() > 10);
        let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
        let (center, side) = (mean(&part), mean(&adjacent));
        println!("style {style}: center {center:.5}, adjacent {side:.5}");
        assert!(
            center > 0.002 && center < side * 0.72,
            "part groove is absent or cuts through the scalp"
        );
    }
}

#[test]
fn sculpted_sweeps_have_mirrored_pigment_flow_and_close_crop_has_finer_matte_grain() {
    use std::collections::BTreeMap;
    let mut editor = Editor::default();
    let neutral = character_scene(editor.character()).unwrap();
    let default = hair(&neutral.parts);
    let mut fields = Vec::new();
    for style in 1..4 {
        editor
            .apply(Command::SetAppearance(Appearance::Hair, style))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let cap = hair(&scene.parts);
        assert!(
            cap.tints.is_some(),
            "style {style} lacks authored directional pigment"
        );
        let mut atlas = BTreeMap::new();
        for (i, &[u, v]) in cap.mesh.uvs.iter().enumerate() {
            let tint = cap.vertex_tint(i);
            assert!(tint[3] == 255 && tint[..3].iter().all(|&c| c >= 165));
            let column = (u * 96.).round();
            if (u * 96. - column).abs() < 0.00001 {
                let key = ((column as u32) % 96, v.to_bits());
                if let Some(prior) = atlas.insert(key, tint) {
                    assert_eq!(prior, tint, "UV seam");
                }
            }
        }
        if style == 3 {
            assert!(cap.material.roughness > default.material.roughness);
        } else {
            assert!(cap.material.roughness < default.material.roughness);
        }
        editor
            .apply(Command::SetAppearance(Appearance::HairColor, 4))
            .unwrap();
        editor
            .apply(Command::SetMorph(Morph::HeadWidth, 800))
            .unwrap();
        let variant = character_scene(editor.character()).unwrap();
        let changed = hair(&variant.parts);
        assert_eq!(cap.tints, changed.tints);
        assert_eq!(cap.mesh.indices, changed.mesh.indices);
        editor
            .apply(Command::SetAppearance(Appearance::HairColor, 0))
            .unwrap();
        editor
            .apply(Command::SetMorph(Morph::HeadWidth, 0))
            .unwrap();
        fields.push(atlas);
    }
    let (left, right) = (&fields[0], &fields[1]);
    let mut mirrored = 0;
    let mut different = 0;
    for (&(u, v), tint) in left {
        if let Some(other) = right.get(&((96 - u) % 96, v)) {
            assert!(
                tint[0].abs_diff(other[0]) <= 1,
                "mirrored sweep differs at {u},{v}"
            );
            mirrored += 1;
        }
        if let Some(other) = right.get(&(u, v))
            && tint[0].abs_diff(other[0]) > 10
        {
            different += 1;
        }
    }
    assert!(
        mirrored > 400 && different > 150,
        "mirrored {mirrored}, distinct same-side {different}"
    );
    let fine = &fields[2];
    let ring = left
        .keys()
        .find_map(|&(u, v)| {
            (u == 0 && (0..96).all(|i| left.contains_key(&(i, v)) && fine.contains_key(&(i, v))))
                .then_some(v)
        })
        .expect("full scalp ring");
    let peaks = |atlas: &BTreeMap<(u32, u32), [u8; 4]>| {
        (0..96)
            .filter(|&i| {
                let a = atlas[&((i + 95) % 96, ring)][0];
                let b = atlas[&(i, ring)][0];
                let c = atlas[&((i + 1) % 96, ring)][0];
                b > a && b >= c
            })
            .count()
    };
    let (sweep_peaks, fine_peaks) = (peaks(left), peaks(fine));
    eprintln!(
        "mirrored={mirrored}, same-side different={different}, sweep peaks={sweep_peaks}, close crop peaks={fine_peaks}"
    );
    assert!(
        fine_peaks >= sweep_peaks * 3 / 2,
        "close crop grain not finer"
    );
}

#[test]
fn swept_pigment_is_continuous_across_the_canonical_crown_pole() {
    use std::collections::BTreeMap;
    let mut editor = Editor::default();
    let scalp = formwright_geometry::standing_body(editor.character());
    let atlas = scalp
        .uvs
        .iter()
        .zip(&scalp.positions)
        .map(|(uv, p)| (uv.map(f32::to_bits), *p))
        .collect::<BTreeMap<_, _>>();
    for style in [1, 2] {
        editor
            .apply(Command::SetAppearance(Appearance::Hair, style))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let cap = hair(&scene.parts);
        let samples = cap
            .mesh
            .uvs
            .iter()
            .enumerate()
            .filter_map(|(i, uv)| {
                let p = atlas.get(&uv.map(f32::to_bits))?;
                (p[1] > 1.77).then_some((*p, cap.vertex_tint(i)[0]))
            })
            .collect::<Vec<_>>();
        let mut checked = 0;
        let mut max_delta = 0;
        for (i, (a, x)) in samples.iter().enumerate() {
            for (b, y) in &samples[i + 1..] {
                let d2 = a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>();
                if d2 < 0.002_f32.powi(2) {
                    checked += 1;
                    max_delta = max_delta.max(x.abs_diff(*y));
                }
            }
        }
        println!(
            "sweep {style}: {checked} close canonical crown pairs, max pigment delta {max_delta}"
        );
        assert!(
            checked > 100 && max_delta <= 18,
            "angular pigment discontinuity at crown"
        );
    }
}

#[test]
fn fifth_coiled_crop_has_bounded_relief_and_stable_pigment() {
    let mut e = Editor::default();
    e.apply(Command::SetAppearance(Appearance::Hair, 4))
        .unwrap();
    let scene = character_scene(e.character()).unwrap();
    let cap = hair(&scene.parts);
    let tint = cap.tints.as_ref().unwrap();
    let min = tint.iter().map(|v| v[0]).min().unwrap();
    let max = tint.iter().map(|v| v[0]).max().unwrap();
    assert!(min >= 170 && max - min >= 30);
    assert!(
        tint.iter()
            .all(|v| v[0] == v[1] && v[1] == v[2] && v[3] == 255)
    );
    assert!(cap.material.roughness >= 0.75);
    let skin = formwright_geometry::standing_body(e.character());
    let nearest = |p: &[f32; 3]| {
        skin.positions
            .iter()
            .map(|v| p.iter().zip(v).map(|(a, b)| (a - b).powi(2)).sum::<f32>())
            .fold(f32::INFINITY, f32::min)
            .sqrt()
    };
    let gap = cap.mesh.positions.iter().map(nearest).fold(0., f32::max);
    assert!(
        (0.009..0.025).contains(&gap),
        "maximum scalp distance {gap}"
    );
    e.apply(Command::SetAppearance(Appearance::HairColor, 4))
        .unwrap();
    e.apply(Command::SetMorph(Morph::HeadWidth, 1000)).unwrap();
    let morphed = character_scene(e.character()).unwrap();
    let changed = hair(&morphed.parts);
    assert_ne!(changed.material.color, cap.material.color);
    assert_ne!(changed.mesh.positions, cap.mesh.positions);
    assert_eq!(changed.mesh.indices, cap.mesh.indices);
    assert_eq!(changed.tints.as_ref(), Some(tint));
}
