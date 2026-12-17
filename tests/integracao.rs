
use ara1263::nucleo::{analyze, demo, grafico_svg, parse_input, Contract};
use ara1263::web::PAGE;
#[test]
fn demo_urgent_and_tasks() {
    let r = demo();
    assert_eq!(r.items.len(), 6);
    assert!(r.urgent >= 2);
    assert!(!r.tasks.is_empty());
    assert_eq!(r.monthly_exposure, 26450.0);
}
#[test]
fn sorted_by_urgency() {
    let s: Vec<f64> = demo().items.iter().map(|i| i.score).collect();
    let mut sorted = s.clone();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap());
    assert_eq!(s, sorted);
}
#[test]
fn notice_window_closed_is_urgent() {
    let c = vec![Contract { name: "X".into(), counterparty: "Y".into(), monthly: 100.0,
        renewal_days: 10, notice_days: 30, auto_renew: true, missing_clauses: 0 }];
    let r = analyze(&c).unwrap();
    assert_eq!(r.items[0].status, "attention");
    assert!(r.tasks.iter().any(|t| t.contains("notice deadline passed")));
}
#[test]
fn validation() {
    assert!(analyze(&[]).is_err());
    assert!(parse_input("{}").is_err());
}
#[test]
fn parse_bare_array_and_wrapper() {
    let one = r#"[{"name":"X","counterparty":"Y","monthly":100,"renewalDays":200,"noticeDays":30,"autoRenew":false,"missingClauses":0}]"#;
    assert_eq!(parse_input(one).unwrap().items.len(), 1);
    let wrapped = format!("{{\"contracts\":{}}}", one);
    assert_eq!(parse_input(&wrapped).unwrap().items.len(), 1);
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Logistics SLA"));
}
#[test]
fn i18n_keys_and_selector() {
    // Each dictionary key appears exactly 3 times (en/pt/es).
    for key in ["\"title\":", "\"subtitle\":", "\"hero\":", "\"run\":", "\"analyze\":", "\"results\":", "\"footer\":", "\"s1\":", "\"s4\":"] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {}", key);
    }
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1263-lang", "||\"en\""] {
        assert!(PAGE.contains(s), "missing {}", s);
    }
}
#[test]
fn readmes_link() {
    let en = std::fs::read_to_string("README.md").unwrap();
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    let es = std::fs::read_to_string("README.es.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(pt.contains("README.md") && pt.contains("README.es.md"));
    assert!(es.contains("README.md") && es.contains("README.pt-BR.md"));
}
