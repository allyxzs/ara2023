//! Core logic for ARA 2023 — Power Line Robot Inspector (no external crates).
use crate::json::{escapar, Valor};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Resultado {
    pub nome: String,
    pub score: f64,
    pub band: &'static str,
    pub primary: f64,
    pub secondary: f64,
    pub note: &'static str,
}

pub fn clamp(v: f64) -> f64 {
    v.max(0.0).min(100.0)
}
pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
pub fn band(score: f64) -> &'static str {
    if score >= 80.0 {
        "good"
    } else if score >= 60.0 {
        "watch"
    } else if score >= 40.0 {
        "alert"
    } else {
        "critical"
    }
}
pub fn num(item: &Valor, chave: &str) -> f64 {
    item.get(chave).map(|v| v.numero()).unwrap_or(0.0)
}
pub fn resultado(item: &Valor, score: f64, primary: f64, secondary: f64, note: &'static str) -> Resultado {
    let score = round2(clamp(score));
    Resultado {
        nome: item.get("name").map(|v| v.texto().to_string()).unwrap_or_else(|| "?".into()),
        score,
        band: band(score),
        primary,
        secondary,
        note,
    }
}

/// Health from corrosion, vibration, conductor heat and faults; priority is
/// the inverse of health, crawler hours grow with span and fault stops.
pub fn avaliar(itens: &[Valor]) -> Vec<Resultado> {
    itens.iter().map(|it| {
        let span = num(it, "span_m");
        let corrosion = num(it, "corrosion_pct");
        let vibration = num(it, "vibration_mm_s");
        let temp = num(it, "temp_c");
        let faults = num(it, "faults");
        let score = clamp(100.0 - corrosion * 0.9 - vibration * 4.0 - faults * 7.0
            - (temp - 60.0).max(0.0) * 0.5);
        let hours = span / 180.0 + faults * 0.5;
        let note = if faults >= 4.0 { "urgent: multiple faults" }
            else if corrosion >= 40.0 { "corrosion treatment" }
            else if vibration >= 5.0 { "check dampers" }
            else { "routine pass" };
        resultado(it, score, round2(100.0 - score), round2(hours), note)
    }).collect()
}

fn item(nome: &str, campos: &[(&str, f64)]) -> Valor {
    let mut mapa = BTreeMap::new();
    mapa.insert("name".to_string(), Valor::Texto(nome.to_string()));
    for (k, v) in campos {
        mapa.insert(k.to_string(), Valor::Num(*v));
    }
    Valor::Objeto(mapa)
}

pub fn demo_itens() -> Vec<Valor> {
    vec![
    item("Pylon 12-13", &[("span_m", 380.0), ("corrosion_pct", 18.0), ("vibration_mm_s", 2.1), ("temp_c", 54.0), ("faults", 1.0)]),
    item("River Crossing", &[("span_m", 640.0), ("corrosion_pct", 34.0), ("vibration_mm_s", 4.8), ("temp_c", 71.0), ("faults", 3.0)]),
    item("Hill Ridge 4", &[("span_m", 290.0), ("corrosion_pct", 9.0), ("vibration_mm_s", 1.2), ("temp_c", 47.0), ("faults", 0.0)]),
    item("Substation Feed", &[("span_m", 210.0), ("corrosion_pct", 52.0), ("vibration_mm_s", 6.5), ("temp_c", 83.0), ("faults", 5.0)]),
    item("Forest Span 9", &[("span_m", 450.0), ("corrosion_pct", 26.0), ("vibration_mm_s", 3.4), ("temp_c", 62.0), ("faults", 2.0)])
    ]
}

pub fn resumir(resultados: &[Resultado]) -> (usize, f64, usize, String) {
    let count = resultados.len();
    if count == 0 {
        return (0, 0.0, 0, "-".to_string());
    }
    let avg = round2(resultados.iter().map(|r| r.score).sum::<f64>() / count as f64);
    let alerts = resultados.iter().filter(|r| r.band == "alert" || r.band == "critical").count();
    let worst = resultados
        .iter()
        .min_by(|x, y| x.score.partial_cmp(&y.score).unwrap())
        .map(|r| r.nome.clone())
        .unwrap_or_else(|| "-".into());
    (count, avg, alerts, worst)
}

pub fn payload_json(itens: &[Valor]) -> String {
    let resultados = avaliar(itens);
    let (count, avg, alerts, worst) = resumir(&resultados);
    let items: Vec<String> = resultados
        .iter()
        .map(|r| {
            format!(
                "{{\"name\":\"{}\",\"score\":{},\"band\":\"{}\",\"primary\":{},\"secondary\":{},\"note\":\"{}\"}}",
                escapar(&r.nome), r.score, r.band, r.primary, r.secondary, escapar(r.note)
            )
        })
        .collect();
    format!(
        "{{\"items\":[{}],\"summary\":{{\"count\":{},\"avg_score\":{},\"alerts\":{},\"worst\":\"{}\"}}}}",
        items.join(","), count, avg, alerts, escapar(&worst)
    )
}

pub fn demo_texto() -> String {
    let resultados = avaliar(&demo_itens());
    let (count, avg, alerts, worst) = resumir(&resultados);
    let mut linhas = vec![format!("ARA 2023 — Power Line Robot Inspector (demo, 2026-12-18)")];
    for r in &resultados {
        linhas.push(format!(
            "- {:<18} score {:6.1}  {:<8} priority {:7.1}  crawler (h) {:7.1}  {}",
            r.nome, r.score, r.band, r.primary, r.secondary, r.note
        ));
    }
    linhas.push(format!("{} items · avg score {:.1} · {} alerts · worst {}", count, avg, alerts, worst));
    linhas.join("\n")
}
