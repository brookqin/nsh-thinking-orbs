use nsh_thinking_orbs::{Detail, OrbVariant, frame_geometry};
use serde_json::Value;

fn matches<const N: usize>(actual: [f64; N], expected: &[Value]) -> bool {
    actual
        .into_iter()
        .zip(expected)
        .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.0001)
}

#[test]
fn reference_geometry_matches_all_original_samples() {
    let samples: Value = serde_json::from_str(include_str!("upstream-golden.json")).unwrap();
    let cases = samples["cases"].as_array().unwrap();
    assert_eq!(cases.len(), OrbVariant::ALL.len() * 2 * 4);
    for case in cases {
        let mode = OrbVariant::from_name(case["state"].as_str().unwrap()).unwrap();
        let detail = if case["size"] == 20 {
            Detail::Compact
        } else {
            Detail::Regular
        };
        let seconds = case["seconds"].as_f64().unwrap();
        let actual = frame_geometry(mode, detail, seconds);
        let mut dots = actual.dots;
        let expected = case["dots"].as_array().unwrap();
        assert_eq!(
            dots.len() * 6,
            expected.len(),
            "{mode:?} {detail:?} {seconds}"
        );
        assert!(dots.windows(2).all(|w| w[0].z <= w[1].z));
        // Match tied or numerically indistinguishable depth by point values;
        // their order can differ by an ulp across JS and Rust libm.
        for tuple in expected.chunks_exact(6) {
            let pos = dots
                .iter()
                .position(|p| matches([p.x, p.y, p.z, p.radius, p.white, p.alpha], tuple));
            assert!(pos.is_some(), "{mode:?} {detail:?} {seconds}: {tuple:?}");
            dots.swap_remove(pos.unwrap());
        }
        let lines = case["lines"].as_array().unwrap();
        assert_eq!(
            actual.lines.len() * 7,
            lines.len(),
            "{mode:?} {detail:?} {seconds}"
        );
        for (l, tuple) in actual.lines.iter().zip(lines.chunks_exact(7)) {
            assert!(
                matches([l.x1, l.y1, l.x2, l.y2, l.white, l.alpha, l.width], tuple),
                "{mode:?} {detail:?} {seconds}: {tuple:?}, {l:?}"
            );
        }
    }
}
