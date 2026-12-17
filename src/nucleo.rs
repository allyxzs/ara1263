
//! Contract assistant core: renewals, notice windows, missing clauses -> tasks.
#[derive(Clone, Debug)]
pub struct Contract {
    pub name: String,
    pub counterparty: String,
    pub monthly: f64,
    pub renewal_days: i64,
    pub notice_days: i64,
    pub auto_renew: bool,
    pub missing_clauses: i64,
}
#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub score: f64,
    pub status: String,
    pub detail: String,
}
#[derive(Clone, Debug)]
pub struct Result_ {
    pub items: Vec<Item>,
    pub stats: Vec<String>,
    pub monthly_exposure: f64,
    pub urgent: usize,
    pub tasks: Vec<String>,
}
pub fn demo_contracts() -> Vec<Contract> {
    vec![
        Contract { name: "Cloud hosting".into(), counterparty: "Nimbus Ltd".into(), monthly: 4200.0, renewal_days: 18, notice_days: 30, auto_renew: true, missing_clauses: 1 },
        Contract { name: "Office lease".into(), counterparty: "Centro Imoveis".into(), monthly: 9500.0, renewal_days: 210, notice_days: 90, auto_renew: false, missing_clauses: 0 },
        Contract { name: "CRM licenses".into(), counterparty: "SalesFlow".into(), monthly: 1850.0, renewal_days: 45, notice_days: 30, auto_renew: true, missing_clauses: 2 },
        Contract { name: "Logistics SLA".into(), counterparty: "RotaSul".into(), monthly: 6700.0, renewal_days: 9, notice_days: 15, auto_renew: false, missing_clauses: 0 },
        Contract { name: "Cleaning service".into(), counterparty: "Brilho SA".into(), monthly: 1200.0, renewal_days: 120, notice_days: 30, auto_renew: true, missing_clauses: 0 },
        Contract { name: "Support retainer".into(), counterparty: "HelpDesk Co".into(), monthly: 3000.0, renewal_days: 75, notice_days: 60, auto_renew: true, missing_clauses: 3 },
    ]
}
pub fn analyze(contracts: &[Contract]) -> std::result::Result<Result_, String> {
    if contracts.is_empty() { return Err("contracts must be a non-empty array".into()); }
    let mut items = Vec::new();
    let mut tasks = Vec::new();
    let mut exposure = 0.0;
    for c in contracts {
        if c.name.trim().is_empty() { return Err("each contract needs a name".into()); }
        if !(0.0..=1e9).contains(&c.monthly) || !(-3650..=3650).contains(&c.renewal_days)
            || !(0..=365).contains(&c.notice_days) || !(0..=50).contains(&c.missing_clauses) {
            return Err(format!("{}: field out of range", c.name));
        }
        exposure += c.monthly;
        let mut urgency: f64 = if c.renewal_days < 0 { 100.0 }
            else if c.renewal_days <= 30 { 90.0 - c.renewal_days as f64 }
            else if c.renewal_days <= 90 { 60.0 - (c.renewal_days as f64 - 30.0) / 3.0 }
            else { (30.0 - (c.renewal_days as f64 - 90.0) / 12.0).max(5.0) };
        let notice_deadline = c.renewal_days - c.notice_days;
        let mut flags: Vec<String> = Vec::new();
        if c.renewal_days < 0 { flags.push(format!("expired {}d ago", -c.renewal_days)); }
        else if notice_deadline < 0 {
            flags.push(format!("notice window closed {}d ago", -notice_deadline));
            urgency = (urgency + 15.0).min(100.0);
            tasks.push(format!("{}: notice deadline passed — check auto-renew terms today", c.name));
        } else if notice_deadline <= 14 {
            flags.push(format!("decide within {}d (notice deadline)", notice_deadline));
            tasks.push(format!("{}: decide renew/cancel within {}d", c.name, notice_deadline));
        }
        if c.auto_renew && c.renewal_days >= 0 && c.renewal_days <= 60 {
            flags.push("auto-renews soon".into());
            tasks.push(format!("{}: confirm price before auto-renewal in {}d", c.name, c.renewal_days));
        }
        if c.missing_clauses > 0 {
            flags.push(format!("{} missing clause(s)", c.missing_clauses));
            urgency = (urgency + c.missing_clauses as f64 * 4.0).min(100.0);
            tasks.push(format!("{}: request {} missing clause(s) from {}", c.name, c.missing_clauses, c.counterparty));
        }
        if c.renewal_days >= 0 && c.renewal_days <= 30 {
            tasks.push(format!("{}: renewal in {}d — prepare signature pack", c.name, c.renewal_days));
        }
        let score = (urgency * 10.0).round() / 10.0;
        let status = if score >= 55.0 { "attention" } else { "ok" }.to_string();
        let detail = format!("{} · {:.0}/month · renews in {}d · notice {}d{}",
            c.counterparty, c.monthly, c.renewal_days, c.notice_days,
            if flags.is_empty() { " · on track".to_string() } else { format!(" · {}", flags.join("; ")) });
        items.push(Item { name: c.name.clone(), score, status, detail });
    }
    items.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap());
    let urgent = items.iter().filter(|i| i.status == "attention").count();
    let stats = vec![items.len().to_string(), format!("{:.0}", exposure), urgent.to_string(), tasks.len().to_string()];
    Ok(Result_ { items, stats, monthly_exposure: exposure, urgent, tasks })
}
pub fn demo() -> Result_ { analyze(&demo_contracts()).unwrap() }
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn result_json(r: &Result_) -> String {
    let items: Vec<String> = r.items.iter().map(|i| format!(
        "{{\"name\":\"{}\",\"score\":{},\"status\":\"{}\",\"detail\":\"{}\"}}",
        esc(&i.name), i.score, i.status, esc(&i.detail))).collect();
    let stats: Vec<String> = r.stats.iter().map(|s| format!("\"{}\"", esc(s))).collect();
    let tasks: Vec<String> = r.tasks.iter().map(|s| format!("\"{}\"", esc(s))).collect();
    format!("{{\"items\":[{}],\"stats\":[{}],\"summary\":{{\"contracts\":{},\"monthlyExposure\":{},\"urgent\":{},\"tasks\":[{}]}}}}",
        items.join(","), stats.join(","), r.items.len(), r.monthly_exposure, r.urgent, tasks.join(","))
}
pub fn grafico_svg() -> String {
    let r = demo();
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 860 {}\"><rect width=\"100%\" height=\"100%\" fill=\"#120d24\"/><text x=\"30\" y=\"40\" fill=\"#a78bfa\" font-size=\"24\" font-weight=\"bold\">ARA 1263 · Renewal urgency</text>\n", 90 + r.items.len() * 44);
    for (i, it) in r.items.iter().enumerate() {
        let y = 70 + i * 44;
        let w = it.score * 4.6;
        s += &format!("<text x=\"30\" y=\"{}\" fill=\"#f4f1ea\" font-size=\"16\">{}</text><rect x=\"230\" y=\"{}\" width=\"{:.1}\" height=\"24\" rx=\"8\" fill=\"#a78bfa\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#a78bfa\" font-size=\"16\">{}</text>\n",
            y + 18, it.name, y, w, 240.0 + w, y + 18, it.score);
    }
    s + "</svg>\n"
}
// Minimal field extraction for the documented flat-object JSON shape (stdlib only).
fn str_field(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = &obj[i..];
    let q = rest.find('"')? + 1;
    let end = rest[q..].find('"')? + q;
    Some(rest[q..end].to_string())
}
fn num_field(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start_matches([':', ' ', '\t', '\n']);
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '-' || c == '.')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
fn bool_field(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    match obj.find(&pat) {
        Some(i) => obj[i + pat.len()..].trim_start_matches([':', ' ']).starts_with("true"),
        None => false,
    }
}
pub fn parse_input(text: &str) -> std::result::Result<Result_, String> {
    let mut contracts = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, ch) in text.char_indices() {
        match ch {
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &text[s..=i];
                        if obj.contains("\"name\"") {
                            contracts.push(Contract {
                                name: str_field(obj, "name").unwrap_or_default(),
                                counterparty: str_field(obj, "counterparty").unwrap_or_default(),
                                monthly: num_field(obj, "monthly").ok_or("monthly is required")?,
                                renewal_days: num_field(obj, "renewalDays").ok_or("renewalDays is required")? as i64,
                                notice_days: num_field(obj, "noticeDays").unwrap_or(30.0) as i64,
                                auto_renew: bool_field(obj, "autoRenew"),
                                missing_clauses: num_field(obj, "missingClauses").unwrap_or(0.0) as i64,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    // Bare array: objects sit at depth 1, handled by retry with a wrapper.
    if contracts.is_empty() && text.trim_start().starts_with('[') {
        return parse_input(&format!("{{\"contracts\":{}}}", text));
    }
    analyze(&contracts)
}
