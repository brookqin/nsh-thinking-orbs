use nsh_thinking_orbs::{Detail, OrbVariant, frame};

#[test]
fn reference_geometry_matches_all_original_samples() {
    let samples: serde_json::Value =
        serde_json::from_str(include_str!("upstream-golden.json")).unwrap();
    for case in samples["cases"].as_array().unwrap() {
        let mode = match case["state"].as_str().unwrap() {
            "searching" => OrbVariant::Searching,
            "breathing" => OrbVariant::Breathing,
            other => panic!("unexpected mode {other}"),
        };
        let detail = if case["size"] == 20 {
            Detail::Compact
        } else {
            Detail::Regular
        };
        let seconds = case["seconds"].as_f64().unwrap();
        let mut actual = frame(mode, detail, seconds);
        let expected = case["dots"].as_array().unwrap();
        assert_eq!(
            actual.len() * 6,
            expected.len(),
            "{mode:?} {detail:?} {seconds}"
        );
        // Match tied or numerically indistinguishable depth by point values;
        // their order can differ by an ulp across JS and Rust libm.
        for tuple in expected.chunks_exact(6) {
            let pos = actual.iter().position(|p| {
                [p.x, p.y, p.z, p.radius, p.white, p.alpha]
                    .into_iter()
                    .zip(tuple)
                    .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.0001)
            });
            assert!(pos.is_some(), "{mode:?} {detail:?} {seconds}: {tuple:?}");
            actual.swap_remove(pos.unwrap());
        }
    }
}
