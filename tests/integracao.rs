use ara2091::grafico::chart_svg;
use ara2091::json::parse_works;
use ara2091::nucleo::{assess, demo_works, score, summary_json};
use ara2091::web::PAGE;
use std::path::Path;

#[test]
fn demo_is_deterministic_sorted_with_summary() {
    let a = assess(&demo_works()).unwrap();
    let b = assess(&demo_works()).unwrap();
    assert_eq!(a.count, 6);
    assert_eq!(a.mean_overall, b.mean_overall);
    assert_eq!(
        a.exhibit_ready + a.exhibit_with_disclosure + a.rework,
        6
    );
    for i in 1..a.ranking.len() {
        assert!(a.ranking[i - 1].overall >= a.ranking[i].overall);
    }
    assert_eq!(a.highest_provenance_risk, "Dream Harvest 400");
}

#[test]
fn authorship_and_label_rules() {
    let works = demo_works();
    let plotter = score(&works[1]); // Plotter Coastlines: human 70, curation 7
    assert_eq!(plotter.authorship_human, 70.0);
    assert_eq!(plotter.label, "human-led");
    let garden = score(&works[3]); // hybrid, curation 9
    assert_eq!(garden.label, "co-created");
    let dream = score(&works[2]); // generative, curation 2
    assert_eq!(dream.label, "system-led");
    assert_eq!(dream.verdict, "rework");
}

#[test]
fn provenance_risk_flags_for_scraped_work() {
    let dream = score(&demo_works()[2]);
    for flag in [
        "dataset-consent-weak",
        "disclosure-weak",
        "sole-authorship-claim",
        "autonomy-uncurated",
        "human-input-minimal",
    ] {
        assert!(dream.flags.iter().any(|f| f == flag), "missing {flag}");
    }
    assert!(dream.provenance_risk >= 75.0);
}

#[test]
fn validation_rejects_bad_system_and_ranges() {
    let mut w = demo_works()[0].clone();
    w.system_type = "laser".into();
    assert!(assess(&[w]).is_err());
    let mut w = demo_works()[0].clone();
    w.curation = 11.0;
    assert!(assess(&[w]).is_err());
    assert!(assess(&[]).is_err());
}

#[test]
fn parse_works_roundtrip_and_json_summary() {
    let raw = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("exemplo/obras.json"),
    )
    .unwrap();
    let works = parse_works(&raw).unwrap();
    assert_eq!(works.len(), 2);
    assert_eq!(works[0].title, "Night Arm Etude");
    assert!(works[1].claims_sole_authorship);
    let json = summary_json(&assess(&works).unwrap());
    assert!(json.contains("\"count\":2"));
    assert!(json.contains("\"label\""));
    assert!(parse_works("{}").is_err());
}

#[test]
fn chart_is_deterministic_lime_svg() {
    let svg = chart_svg();
    assert_eq!(svg, chart_svg());
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("#a3e635"));
    assert!(svg.contains("Arm Study in Lime"));
}

#[test]
fn page_is_trilingual_with_selector_default_and_localstorage() {
    for lang in ["en", "pt", "es"] {
        assert!(PAGE.contains(&format!("data-lang=\"{lang}\"")), "selector {lang}");
        assert!(PAGE.contains(&format!("\"{lang}\":{{")), "dictionary {lang}");
    }
    // Every dictionary key must appear exactly 3 times (en + pt + es).
    for key in [
        "title", "subtitle", "canvas", "indicators", "works", "mean", "cards",
        "authorship", "curation", "provenance", "detail", "flags", "label",
        "try", "curate", "limits", "ok", "err",
        "verdict_exhibit-ready", "label_co-created", "system_arm",
        "flag_dataset-consent-weak", "flag_sole-authorship-claim",
    ] {
        let needle = format!("\"{key}\":");
        assert_eq!(PAGE.matches(&needle).count(), 3, "key {key} in 3 languages");
    }
    assert!(PAGE.contains("localStorage.getItem(\"ara2091-lang\") || \"en\""));
    assert!(PAGE.contains("localStorage.setItem(\"ara2091-lang\""));
    assert!(PAGE.contains("<html lang=\"en\">"));
    assert!(PAGE.contains("#a3e635"), "lime palette present");
    assert!(!PAGE.contains("https://"), "no external resources/CDN");
    assert!(!PAGE.contains("http://"), "no external resources/CDN");
}

#[test]
fn readmes_exist_and_link_to_each_other() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = ["README.md", "README.pt-BR.md", "README.es.md"];
    for f in files {
        let text = std::fs::read_to_string(root.join(f)).expect(f);
        let head = &text[..text.len().min(1200)];
        for other in files {
            if other != f {
                assert!(head.contains(other), "{f} must link {other} at the top");
            }
        }
        assert!(text.contains("assets/demo.gif"), "{f} shows demo.gif");
        assert!(text.contains("127.0.0.1:20910"), "{f} documents the local port");
    }
}
