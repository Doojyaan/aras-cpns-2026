use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

/// Versioned SKD ruleset JSON configuration (e.g., KepmenPANRB 674/2026 or legacy 2024).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SkdRulesetConfig {
    #[serde(default)]
    pub sections: HashMap<String, SectionRule>,
    #[serde(default)]
    pub max_total: i32,
    #[serde(default)]
    pub thresholds: HashMap<String, ThresholdRule>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SectionRule {
    pub count: i32,
    #[serde(default)]
    pub correct: Option<i32>,
    #[serde(default)]
    pub wrong: Option<i32>,
    #[serde(default)]
    pub min: Option<i32>,
    #[serde(default)]
    pub max_option: Option<i32>,
    #[serde(default)]
    pub empty: i32,
    pub max: i32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ThresholdRule {
    #[serde(rename = "TWK", default)]
    pub twk: Option<i32>,
    #[serde(rename = "TIU", default)]
    pub tiu: Option<i32>,
    #[serde(rename = "TKP", default)]
    pub tkp: Option<i32>,
    #[serde(default)]
    pub total: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringOptionInput {
    pub key: String,
    pub text: String,
    pub weight: i32,
}

#[derive(Debug, Clone)]
pub struct ScoringItemInput {
    pub position: i32,
    pub question_id: String,
    pub section: String,
    pub topic: String,
    pub stem: String,
    pub figure_svg: Option<String>,
    pub explanation: String,
    pub options: Vec<ScoringOptionInput>,
    pub selected_key: Option<String>,
    pub flagged: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionScoreDto {
    pub section: String,
    pub score: i32,
    pub max: i32,
    pub threshold: Option<i32>,
    pub passed: Option<bool>,
    pub correct: i32,
    pub answered: i32,
    pub total: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicScoreDto {
    pub section: String,
    pub topic: String,
    pub earned: i32,
    pub max: i32,
    pub count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewOptionDto {
    pub key: String,
    pub text: String,
    pub weight: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewItemDto {
    pub position: i32,
    pub question_id: String,
    pub section: String,
    pub topic: String,
    pub stem: String,
    pub figure_svg: Option<String>,
    pub options: Vec<ReviewOptionDto>,
    pub selected_key: Option<String>,
    pub correct_key: String,
    pub earned: i32,
    pub max: i32,
    pub flagged: bool,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringOutput {
    pub thresholds_applicable: bool,
    pub need_category: String,
    pub sections: Vec<SectionScoreDto>,
    pub total_score: i32,
    pub max_total: i32,
    pub passed_all: Option<bool>,
    pub topics: Vec<TopicScoreDto>,
    pub review: Vec<ReviewItemDto>,
}

fn canonical_section_order(sec: &str) -> usize {
    match sec {
        "TWK" => 0,
        "TIU" => 1,
        "TKP" => 2,
        _ => 99,
    }
}

pub fn normalize_need_category(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    match lower.as_str() {
        "umum" => "umum".to_string(),
        "cumlaude" | "cum laude" | "lulusan terbaik" => "cumlaude".to_string(),
        "diaspora" => "diaspora".to_string(),
        "disabilitas" | "penyandang disabilitas" => "disabilitas".to_string(),
        "papua" | "putra/putri papua" | "pa-pi papua" => "papua".to_string(),
        _ => "umum".to_string(),
    }
}

/// Pure, deterministic SKD scoring engine.
/// Evaluates answers against a versioned ruleset JSON without any database or clock dependency.
pub fn score_skd_attempt(
    ruleset: &SkdRulesetConfig,
    need_category_raw: &str,
    thresholds_applicable: bool,
    items: &[ScoringItemInput],
) -> ScoringOutput {
    let need_category = normalize_need_category(need_category_raw);
    let threshold_rule = ruleset
        .thresholds
        .get(&need_category)
        .or_else(|| ruleset.thresholds.get("umum"));

    #[derive(Default)]
    struct SecAcc {
        score: i32,
        max: i32,
        correct: i32,
        answered: i32,
        total: i32,
    }

    #[derive(Default)]
    struct TopicAcc {
        earned: i32,
        max: i32,
        count: i32,
    }

    let mut sec_map: BTreeMap<(usize, String), SecAcc> = BTreeMap::new();
    let mut topic_map: BTreeMap<(usize, String, String), TopicAcc> = BTreeMap::new();
    let mut review = Vec::with_capacity(items.len());
    let mut total_score = 0;
    let mut max_total = 0;

    for item in items {
        let sec_rule = ruleset.sections.get(&item.section);
        let max_item_score = item
            .options
            .iter()
            .map(|o| o.weight)
            .max()
            .unwrap_or_else(|| {
                sec_rule
                    .and_then(|r| r.correct.or(r.max_option))
                    .unwrap_or(5)
            });

        let correct_key = item
            .options
            .iter()
            .max_by_key(|o| o.weight)
            .map(|o| o.key.clone())
            .unwrap_or_else(|| "A".to_string());

        let (earned, is_answered, is_best) = match item.selected_key.as_deref() {
            Some(sel) if !sel.trim().is_empty() => {
                let matched_opt = item.options.iter().find(|o| o.key.eq_ignore_ascii_case(sel));
                let pts = match matched_opt {
                    Some(opt) => {
                        if let Some(rule) = sec_rule {
                            if rule.max_option.is_some() {
                                // TKP-style weighted scoring (1..5)
                                opt.weight
                            } else if opt.weight >= max_item_score && max_item_score > 0 {
                                rule.correct.unwrap_or(opt.weight)
                            } else {
                                rule.wrong.unwrap_or(0)
                            }
                        } else {
                            opt.weight
                        }
                    }
                    None => sec_rule.and_then(|r| r.wrong).unwrap_or(0),
                };
                let best = matched_opt
                    .map(|o| o.weight >= max_item_score && max_item_score > 0)
                    .unwrap_or(false);
                (pts, true, best)
            }
            _ => {
                let empty_pts = sec_rule.map(|r| r.empty).unwrap_or(0);
                (empty_pts, false, false)
            }
        };

        total_score += earned;
        max_total += max_item_score;

        let order = canonical_section_order(&item.section);
        let sacc = sec_map
            .entry((order, item.section.clone()))
            .or_default();
        sacc.score += earned;
        sacc.max += max_item_score;
        sacc.total += 1;
        if is_answered {
            sacc.answered += 1;
        }
        if is_best {
            sacc.correct += 1;
        }

        let tacc = topic_map
            .entry((order, item.section.clone(), item.topic.clone()))
            .or_default();
        tacc.earned += earned;
        tacc.max += max_item_score;
        tacc.count += 1;

        review.push(ReviewItemDto {
            position: item.position,
            question_id: item.question_id.clone(),
            section: item.section.clone(),
            topic: item.topic.clone(),
            stem: item.stem.clone(),
            figure_svg: item.figure_svg.clone(),
            options: item
                .options
                .iter()
                .map(|o| ReviewOptionDto {
                    key: o.key.clone(),
                    text: o.text.clone(),
                    weight: o.weight,
                })
                .collect(),
            selected_key: item.selected_key.clone(),
            correct_key,
            earned,
            max: max_item_score,
            flagged: item.flagged,
            explanation: item.explanation.clone(),
        });
    }

    let mut sections = Vec::with_capacity(sec_map.len());
    let mut all_section_checks_passed = true;

    for ((_, sec_name), acc) in sec_map {
        let threshold = if thresholds_applicable {
            threshold_rule.and_then(|tr| match sec_name.as_str() {
                "TWK" => tr.twk,
                "TIU" => tr.tiu,
                "TKP" => tr.tkp,
                _ => None,
            })
        } else {
            None
        };

        let passed = threshold.map(|min_val| acc.score >= min_val);
        if let Some(false) = passed {
            all_section_checks_passed = false;
        }

        sections.push(SectionScoreDto {
            section: sec_name,
            score: acc.score,
            max: acc.max,
            threshold,
            passed,
            correct: acc.correct,
            answered: acc.answered,
            total: acc.total,
        });
    }

    let passed_all = if thresholds_applicable {
        let total_ok = threshold_rule
            .and_then(|tr| tr.total)
            .map(|min_total| total_score >= min_total)
            .unwrap_or(true);
        Some(all_section_checks_passed && total_ok)
    } else {
        None
    };

    let topics = topic_map
        .into_iter()
        .map(|((_, section, topic), acc)| TopicScoreDto {
            section,
            topic,
            earned: acc.earned,
            max: acc.max,
            count: acc.count,
        })
        .collect();

    ScoringOutput {
        thresholds_applicable,
        need_category,
        sections,
        total_score,
        max_total,
        passed_all,
        topics,
        review,
    }
}
