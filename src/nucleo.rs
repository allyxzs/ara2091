//! Core of ARA 2091 Autonomous Art Studio Lab.
//!
//! A robot arm can paint all night — the hard questions are who authored
//! the work, whose images trained the system, how much curation happened
//! and what the label on the wall should honestly say. This lab scores
//! autonomous-art works you describe: human authorship share, curation
//! strength, artistic score and provenance risk, with a recommended
//! disclosure label per work. It generates no art and settles no legal
//! question: it reasons over the numbers you give it.

#[derive(Debug, Clone)]
pub struct Work {
    pub id: String,
    pub title: String,
    pub system_type: String, // plotter | arm | generative | hybrid
    pub human_input_pct: f64, // 0..100
    pub autonomy_pct: f64,    // 0..100
    pub curation: f64,        // 0..10 selection/editing effort
    pub iterations: f64,      // candidates generated/reviewed
    pub dataset_consent: f64, // 0..10 consent/licensing clarity of training data
    pub disclosure: f64,      // 0..10 label/process disclosure clarity
    pub novelty: f64,         // 0..10
    pub craft: f64,           // 0..10 execution quality
    pub claims_sole_authorship: bool,
}

#[derive(Debug, Clone)]
pub struct Scored {
    pub work: Work,
    pub authorship_human: f64,
    pub curation_score: f64,
    pub artistic_score: f64,
    pub provenance_risk: f64,
    pub overall: f64,
    pub label: String,
    pub verdict: String,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Summary {
    pub count: usize,
    pub mean_overall: f64,
    pub exhibit_ready: usize,
    pub exhibit_with_disclosure: usize,
    pub rework: usize,
    pub highest_provenance_risk: String,
    pub ranking: Vec<Scored>,
}

fn r1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}
fn clamp100(x: f64) -> f64 {
    x.max(0.0).min(100.0)
}

pub fn validate(w: &Work) -> Result<(), String> {
    if !["plotter", "arm", "generative", "hybrid"].contains(&w.system_type.as_str()) {
        return Err(format!(
            "work {}: systemType must be plotter, arm, generative or hybrid",
            w.id
        ));
    }
    for (name, v, lo, hi) in [
        ("humanInputPct", w.human_input_pct, 0.0, 100.0),
        ("autonomyPct", w.autonomy_pct, 0.0, 100.0),
        ("curation", w.curation, 0.0, 10.0),
        ("iterations", w.iterations, 0.0, 100000.0),
        ("datasetConsent", w.dataset_consent, 0.0, 10.0),
        ("disclosure", w.disclosure, 0.0, 10.0),
        ("novelty", w.novelty, 0.0, 10.0),
        ("craft", w.craft, 0.0, 10.0),
    ] {
        if !(lo..=hi).contains(&v) {
            return Err(format!("work {}: {} must be {}..{}", w.id, name, lo, hi));
        }
    }
    Ok(())
}

pub fn score(w: &Work) -> Scored {
    // Human authorship: direct human input (60) + curation effort (40).
    let authorship_human = r1(clamp100(w.human_input_pct * 0.6 + w.curation * 4.0));
    // Curation: effort (60) + candidates reviewed up to 100 (25) + craft (15).
    let curation_score = r1(clamp100(
        w.curation * 6.0 + w.iterations.min(100.0) / 100.0 * 25.0 + w.craft * 1.5,
    ));
    let artistic_score = r1(clamp100(w.novelty * 5.0 + w.craft * 5.0));
    // Provenance risk: weak dataset consent (40), weak disclosure (30),
    // high autonomy (20), sole-authorship claim (10).
    let provenance_risk = r1(clamp100(
        (10.0 - w.dataset_consent) * 4.0
            + (10.0 - w.disclosure) * 3.0
            + w.autonomy_pct * 0.2
            + if w.claims_sole_authorship { 10.0 } else { 0.0 },
    ));
    let overall = r1(artistic_score * 0.35
        + curation_score * 0.25
        + authorship_human * 0.20
        + (100.0 - provenance_risk) * 0.20);

    let mut flags = Vec::new();
    if w.dataset_consent < 5.0 {
        flags.push("dataset-consent-weak".to_string());
    }
    if w.disclosure < 5.0 {
        flags.push("disclosure-weak".to_string());
    }
    if w.claims_sole_authorship {
        flags.push("sole-authorship-claim".to_string());
    }
    if w.autonomy_pct >= 70.0 && w.curation < 4.0 {
        flags.push("autonomy-uncurated".to_string());
    }
    if w.iterations < 5.0 {
        flags.push("few-iterations".to_string());
    }
    if w.human_input_pct < 10.0 {
        flags.push("human-input-minimal".to_string());
    }

    let label = if authorship_human >= 65.0 {
        "human-led"
    } else if authorship_human >= 35.0 {
        "co-created"
    } else if w.curation >= 5.0 {
        "system-led-curated"
    } else {
        "system-led"
    }
    .to_string();

    let verdict = if provenance_risk >= 75.0 || overall < 50.0 {
        "rework"
    } else if overall >= 70.0 && provenance_risk < 50.0 {
        "exhibit-ready"
    } else {
        "exhibit-with-disclosure"
    }
    .to_string();

    Scored {
        work: w.clone(),
        authorship_human,
        curation_score,
        artistic_score,
        provenance_risk,
        overall,
        label,
        verdict,
        flags,
    }
}

pub fn assess(works: &[Work]) -> Result<Summary, String> {
    if works.is_empty() {
        return Err("no works found".into());
    }
    for w in works {
        validate(w)?;
    }
    let mut ranking: Vec<Scored> = works.iter().map(score).collect();
    ranking.sort_by(|a, b| b.overall.partial_cmp(&a.overall).unwrap());
    let count = ranking.len();
    let riskiest = ranking
        .iter()
        .max_by(|a, b| a.provenance_risk.partial_cmp(&b.provenance_risk).unwrap())
        .unwrap()
        .work
        .title
        .clone();
    Ok(Summary {
        count,
        mean_overall: r1(ranking.iter().map(|s| s.overall).sum::<f64>() / count as f64),
        exhibit_ready: ranking.iter().filter(|s| s.verdict == "exhibit-ready").count(),
        exhibit_with_disclosure: ranking
            .iter()
            .filter(|s| s.verdict == "exhibit-with-disclosure")
            .count(),
        rework: ranking.iter().filter(|s| s.verdict == "rework").count(),
        highest_provenance_risk: riskiest,
        ranking,
    })
}

pub fn demo_works() -> Vec<Work> {
    let mk = |id: &str, title: &str, system_type: &str, human: f64, autonomy: f64,
              curation: f64, iterations: f64, consent: f64, disclosure: f64,
              novelty: f64, craft: f64, sole: bool| Work {
        id: id.into(),
        title: title.into(),
        system_type: system_type.into(),
        human_input_pct: human,
        autonomy_pct: autonomy,
        curation,
        iterations,
        dataset_consent: consent,
        disclosure,
        novelty,
        craft,
        claims_sole_authorship: sole,
    };
    vec![
        mk("W1", "Arm Study in Lime", "arm", 55.0, 45.0, 8.0, 60.0, 9.0, 9.0, 7.0, 8.0, false),
        mk("W2", "Plotter Coastlines", "plotter", 70.0, 30.0, 7.0, 40.0, 10.0, 8.0, 6.0, 9.0, false),
        mk("W3", "Dream Harvest 400", "generative", 5.0, 95.0, 2.0, 400.0, 2.0, 2.0, 8.0, 6.0, true),
        mk("W4", "Curated Machine Garden", "hybrid", 35.0, 65.0, 9.0, 120.0, 8.0, 9.0, 9.0, 8.0, false),
        mk("W5", "First Print, Signed", "generative", 10.0, 90.0, 1.0, 3.0, 4.0, 3.0, 5.0, 5.0, true),
        mk("W6", "Studio Assistant Etchings", "arm", 45.0, 55.0, 6.0, 25.0, 7.0, 7.0, 6.0, 7.0, false),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|x| {
            let flags: Vec<String> = x.flags.iter().map(|f| format!("\"{}\"", f)).collect();
            format!(
                "{{\"id\":\"{}\",\"title\":\"{}\",\"systemType\":\"{}\",\"humanInputPct\":{},\"autonomyPct\":{},\"curation\":{},\"iterations\":{},\"datasetConsent\":{},\"disclosure\":{},\"novelty\":{},\"craft\":{},\"claimsSoleAuthorship\":{},\"authorshipHuman\":{},\"curationScore\":{},\"artisticScore\":{},\"provenanceRisk\":{},\"overall\":{},\"label\":\"{}\",\"verdict\":\"{}\",\"flags\":[{}]}}",
                esc(&x.work.id), esc(&x.work.title), esc(&x.work.system_type),
                x.work.human_input_pct, x.work.autonomy_pct, x.work.curation,
                x.work.iterations, x.work.dataset_consent, x.work.disclosure,
                x.work.novelty, x.work.craft, x.work.claims_sole_authorship,
                x.authorship_human, x.curation_score, x.artistic_score,
                x.provenance_risk, x.overall, x.label, x.verdict, flags.join(",")
            )
        })
        .collect();
    format!(
        "{{\"count\":{},\"meanOverall\":{},\"exhibitReady\":{},\"exhibitWithDisclosure\":{},\"rework\":{},\"highestProvenanceRisk\":\"{}\",\"works\":[{}]}}",
        s.count, s.mean_overall, s.exhibit_ready, s.exhibit_with_disclosure,
        s.rework, esc(&s.highest_provenance_risk), items.join(",")
    )
}
