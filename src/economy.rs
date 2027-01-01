use crate::{
    companions::{rows, val},
    store::Result,
    tasks::num,
    App, Msg,
};
use chrono::{DateTime, Datelike, Days, Months, NaiveDate, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;
use iced::{widget::scrollable, window, Task};
use serde_json::{json, Value};

pub const CATEGORIES: [&str; 12] = [
    "Guild Trader Sales",
    "Loot & Rewards",
    "Purchases",
    "Listing Fees",
    "Crafting Materials",
    "Repairs",
    "Upgrades",
    "Housing & Furnishings",
    "Outfit Station",
    "Wayshrine Travel",
    "Transfers",
    "Other",
];
pub const PERIODS: [&str; 6] = [
    "All time",
    "This week",
    "Last 30 days",
    "Last 6 months",
    "Last 12 months",
    "Custom dates",
];
pub const KINDS: [&str; 4] = ["All types", "Income", "Expense", "Transfer"];
pub fn gold(n: i128) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut s = if n < 0 { "-".to_owned() } else { String::new() };
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            s.push(',')
        }
        s.push(c)
    }
    s.push('g');
    s
}
pub fn display(n: Option<i128>) -> String {
    n.map(gold).unwrap_or_else(|| "Not set".into())
}
pub fn timezone(data: &Value) -> Tz {
    crate::setup::zone(&data["settings"])
        .0
        .parse()
        .unwrap_or(chrono_tz::UTC)
}
pub fn local(stamp: &str, tz: Tz) -> String {
    if let Ok(t) = DateTime::parse_from_rfc3339(stamp) {
        t.with_timezone(&tz).format("%Y-%m-%d %H:%M").to_string()
    } else {
        stamp.replace('T', " ")
    }
}
fn date(s: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| "Enter a valid date as YYYY-MM-DD.".into())
}
fn timestamp(x: &str, tz: Tz) -> Result<String> {
    let t = NaiveDateTime::parse_from_str(x.trim(), "%Y-%m-%d %H:%M")
        .map_err(|_| "Enter a valid date and time as YYYY-MM-DD HH:MM.")?;
    let time = tz
        .from_local_datetime(&t)
        .earliest()
        .ok_or("This local time does not exist. Choose another time after the clock change.")?;
    Ok(time.with_timezone(&Utc).to_rfc3339())
}
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Balance {
    pub carried: Option<i128>,
    pub bank: i128,
    pub income: i128,
    pub expense: i128,
    pub transfers: usize,
}
impl Balance {
    pub fn total(self) -> Option<i128> {
        self.carried.map(|n| n + self.bank)
    }
    pub fn net(self) -> i128 {
        self.income - self.expense
    }
    fn apply(&mut self, t: &Value) {
        let n = num(&t["amount"]) as i128;
        let bank = match val(t, "kind") {
            "transfer" => {
                self.transfers += 1;
                self.bank += n
                    * ((t["toAccount"] != "carried") as i128
                        - (t["fromAccount"] == "bank") as i128);
                return;
            }
            "expense" => {
                self.expense += n;
                -n
            }
            "income" => {
                self.income += n;
                n
            }
            _ => return,
        };
        if t["account"] == "bank" {
            self.bank += bank
        }
    }
}
pub fn opening(data: &Value) -> (Option<i128>, i128) {
    let b = &data["startingBalances"];
    let amount = |x: &Value| {
        if x.is_null() || x == "" {
            None
        } else {
            Some(num(x) as i128)
        }
    };
    if b.is_object() {
        return (amount(&b["carried"]), num(&b["bank"]) as i128);
    }
    let old = &data["startingGold"];
    if old.is_object() {
        return (amount(&old["amount"]), 0);
    }
    if let Some(n) = amount(old) {
        return (Some(n), 0);
    }
    let current = &data["goldBalance"];
    let now = amount(if current.is_object() {
        &current["amount"]
    } else {
        current
    });
    (
        now.map(|x| {
            let mut b = Balance::default();
            for tx in rows(data, "transactions") {
                b.apply(tx)
            }
            x - b.net()
        }),
        0,
    )
}
// Keep live goals in their original records. Old backups and new sessions
// resolve the same IDs without copying goals or touching transactions.
pub fn featured_goal<'a>(data:&'a Value, who:&str)->Option<&'a Value> {
    let chosen=&data["settings"]["featuredGoldGoal"];
    let balances=balances(data);
    rows(data,"items").iter()
        .filter(|t|crate::tasks::economy(t) && t["archived"]!=true && crate::tasks::matches_character(t,who))
        .min_by_key(|t|{
            let reached=t["completed"]==true || crate::tasks::gold_amount(balances,t).is_some_and(|v|v>=crate::tasks::total(t));
            (t["id"]!=*chosen,reached,t["pinned"]!=true)
        })
}

pub fn savings_rate(data:&Value,today:NaiveDate)->Result<i128>{
    let zone=timezone(data);
    let mut totals=Balance::default();
    let mut first=today;
    for t in rows(data,"transactions"){
        if !matches!(val(t,"kind"),"income"|"expense"){continue}
        let stamp=local(val(t,"date"),zone);
        let Some(day)=stamp.get(..10).and_then(|s|date(s).ok()) else{continue};
        if day>today {continue}
        first=first.min(day);
        if (today-day).num_days()<30 {totals.apply(t)}
    }
    if (today-first).num_days()<29 {return Err("Estimate needs 30 days of ledger history.".into())}
    if totals.net()<=0 {return Err("No projected date while 30-day savings are flat or negative.".into())}
    Ok(totals.net())
}
pub fn projection(rate:&Result<i128>,left:i128,today:NaiveDate)->String{
    let net=match rate {Ok(n) if *n>0=>*n,Err(e)=>return e.clone(),_=>return "No positive savings.".into()};
    let days=(left*30+net-1)/net;
    u64::try_from(days).ok().and_then(|d|today.checked_add_days(Days::new(d)))
        .map(|day|format!("Estimated {day} at {} saved per 30 days",gold(net)))
        .unwrap_or_else(||"Projected date is out of range.".into())
}
pub fn balances(data: &Value) -> Balance {
    let (start, bank) = opening(data);
    let mut b = Balance {
        bank,
        ..Default::default()
    };
    for tx in rows(data, "transactions") {
        b.apply(tx)
    }
    b.carried = start.map(|c| c + bank + b.net() - b.bank);
    b
}
#[derive(Debug, Clone)]
pub enum Action {
    History(bool),Month(NaiveDate),Day(usize),
    ToggleChart, ToggleDirection, ToggleRing,
    Start(&'static str),
    Edit(usize),
    Delete(usize),
    Field(&'static str, String),
    Review,
    Confirm,
    Back,
    Cancel,
    More,
    Reset,
    Leave(Option<usize>, Option<window::Id>),
    Discard,
}
use Action::*;
#[derive(Default)]
pub struct State {
    pub history:bool,
    pub month:Option<NaiveDate>,
    pub day:Option<usize>,
    pub chart_hidden: bool,
    pub chart_income: bool,
    pub ring_hidden: bool,
    pub filter: Value,
    pub limit: usize,
    pub form: Option<Form>,
    pub error: String,
    pub leave: Option<Action>,
}
pub struct Form {
    pub mode: String,
    pub original: Value,
    pub index: Option<usize>,
    pub fields: Value,
    pub review: bool,
}
fn whole(s: &str) -> Result<i64> {
    let s = s.trim();
    if s.contains(',')
        && s.split(',').enumerate().any(|(i, p)| {
            if i == 0 {
                p.is_empty() || p.len() > 3
            } else {
                p.len() != 3
            }
        })
    {
        return Err("Use commas only between groups of three digits.".into());
    }
    s.replace(',', "")
        .parse::<i64>()
        .ok()
        .filter(|n| *n >= 0)
        .ok_or("Enter a nonnegative whole amount of gold.".into())
}
pub fn account(x: &Value) -> &'static str {
    if x == "bank" {
        "Bank"
    } else {
        "Carried"
    }
}
pub fn route(t: &Value) -> String {
    if t["kind"] == "transfer" {
        if t["fromAccount"] == "bank" {
            "Bank to Carried"
        } else {
            "Carried to Bank"
        }
    } else {
        account(&t["account"])
    }
    .into()
}
/// Count all income, including reconciled gold. Only actual paid repairs
/// count as spending among reconciled expenses.
pub fn by_category(report: &Report<'_>, income:bool) -> (i128, Vec<(String, i128)>) {
    let mut totals = std::collections::BTreeMap::new();
    let mut total = 0;
    for (_, t, _) in &report.list {
        let kind=if income {"income"}else{"expense"};
        let repair=!income && (t["paidRepair"]==true || t["description"]=="Repairs already paid");
        if t["kind"] != kind || (!income && t["reconciliation"] == true && !repair) {
            continue;
        }
        let amount = i128::from(num(&t["amount"]));
        if amount > 0 {
            *totals.entry(category(t).to_owned()).or_insert(0) += amount;
            total += amount;
        }
    }
    let mut entries: Vec<_> = totals.into_iter().collect();
    entries.sort_by_key(|row| std::cmp::Reverse(row.1));
    (total, entries)
}

pub fn category(t: &Value) -> &str {
    let s = val(t, "category");
    match s.trim() {
        "" if t["kind"] == "income" && t["reconciliation"] == true => "Loot & Rewards",
        "" => "Uncategorized",
        "Services & Travel" => "Outfit Station",
        label => label,
    }
}
pub fn kind(t: &Value) -> &'static str {
    match val(t, "kind") {
        "expense" => "Expense",
        "transfer" => "Transfer",
        _ => "Income",
    }
}
impl Form {
    fn new(d: &Value, mode: &str) -> Self {
        let (carried, bank) = opening(d);
        let fields = json!({"amount":"","carried":carried.map(|n|n.to_string()).unwrap_or_default(),"bank":bank.to_string(),"account":"carried","fromAccount":"carried","toAccount":"bank","description":"","category":match mode{"transfer"=>"Transfers","expense"=>"Repairs",_=>"Loot & Rewards"},"date":Utc::now().with_timezone(&timezone(d)).format("%Y-%m-%d %H:%M").to_string()});
        Self {
            mode: mode.into(),
            fields,
            original: Value::Null,
            index: None,
            review: false,
        }
    }
    fn existing(d: &Value, i: usize, delete: bool) -> Result<Self> {
        let t = rows(d, "transactions")
            .get(i)
            .ok_or("Transaction unavailable.")?;
        let mut f = Self::new(d, if delete { "delete" } else { val(t, "kind") });
        f.original = t.clone();
        f.fields["reconciliation"] = json!(t["reconciliation"] == true);
        f.index = Some(i);
        f.review = delete;
        for k in [
            "account",
            "fromAccount",
            "toAccount",
            "description",
            "category",
        ] {
            if t[k].is_string() {
                f.fields[k] = t[k].clone()
            }
        }
        f.fields["amount"] = json!(num(&t["amount"]).to_string());
        let mut x = local(val(t, "date"), timezone(d));
        if x.len() == 10 {
            x.push_str(" 00:00")
        }
        f.fields["date"] = json!(x);
        Ok(f)
    }
    pub fn difference(&self, d: &Value) -> Result<i128> {
        Ok(whole(val(&self.fields, "amount"))? as i128
            - balances(d)
                .carried
                .ok_or("Set starting balances before reconciling.")?)
    }
    pub fn repairs(&self) -> Result<i128> {
        let raw = val(&self.fields, "repair").trim();
        if raw.is_empty() {
            Ok(0)
        } else {
            Ok(whole(raw)? as i128)
        }
    }
    pub fn breakdown(&self, d: &Value) -> Result<String> {
        let repair = self.repairs()?;
        let net = self.difference(d)?;
        let rest = net + repair;
        let other = if rest > 0 {
            format!("Income   +{}\n", gold(rest))
        } else if rest < 0 {
            format!("Other spending   −{}\n", gold(-rest))
        } else {
            String::new()
        };
        Ok(format!(
            "Previous balance   {}\n{other}Repairs   −{}\nNew balance   {}",
            gold(balances(d).carried.unwrap_or_default()),
            gold(repair),
            gold(whole(val(&self.fields, "amount"))? as i128)
        ))
    }
    fn change(&self, d: &Value) -> Result<Value> {
        let f = &self.fields;
        let mut next = d.clone();
        let now = Utc::now().to_rfc3339();
        if self.mode == "reset" {
            if let Some(bin)=next.get_mut(crate::recovery::BIN).and_then(Value::as_array_mut){
                bin.retain(|v|v["kind"]!="transactions");
            }
            next["transactions"] = json!([]);
            next["trades"] = json!([]);
            next["startingBalances"] = json!({"carried":null,"bank":0,"updatedAt":""});
            for key in ["startingGold", "goldBalance"] {
                next[key] = json!({"amount":null,"updatedAt":""});
            }
            return Ok(next);
        }
        if self.mode == "reconcile" {
            let repair = self.repairs()?;
            let rest = self.difference(d)? + repair;
            for (delta, category, description) in [
                (-repair, "Repairs", "Repairs already paid"),
                (
                    rest,
                    if rest > 0 { "Loot & Rewards" } else { "Other" },
                    "Carried Gold Reconciliation",
                ),
            ] {
                if delta == 0 {
                    continue;
                }
                let mut entry = Form::new(d, if delta > 0 { "income" } else { "expense" });
                entry.fields["amount"] = json!(delta.abs().to_string());
                entry.fields["date"] = f["date"].clone();
                entry.fields["category"] = json!(category);
                entry.fields["description"] = json!(description);
                entry.fields["reconciliation"] = json!(true);
                entry.fields["paidRepair"] = json!(category == "Repairs");
                next = entry.change(&next)?;
            }
            if balances(&next).carried != Some(whole(val(f, "amount"))? as i128) {
                return Err("Reconciliation did not balance.".into());
            }
            return Ok(next);
        }
        if self.mode == "opening" {
            let c = whole(val(f, "carried"))?;
            let b = whole(val(f, "bank"))?;
            if !next["startingBalances"].is_object() {
                next["startingBalances"] = json!({})
            }
            next["startingBalances"]["carried"] = json!(c);
            next["startingBalances"]["bank"] = json!(b);
            next["startingBalances"]["updatedAt"] = json!(now);
            if !next["startingGold"].is_object() {
                next["startingGold"] = json!({})
            }
            next["startingGold"]["amount"] = json!(c);
            next["startingGold"]["updatedAt"] = json!(now);
            return Ok(next);
        }
        // Freeze a legacy current balance before mutating its history.
        if !next["startingBalances"].is_object() {
            let (carried, bank) = opening(d);
            next["startingBalances"] = json!({"carried":carried,"bank":bank,"updatedAt":now});
        }
        if next["transactions"].is_null() {
            next["transactions"] = json!([])
        }
        let items = next["transactions"]
            .as_array_mut()
            .ok_or("Invalid transaction list.")?;
        if let Some(i) = self.index {
            if items.get(i) != Some(&self.original) {
                return Err("This transaction changed. Reopen it before saving.".into());
            }
            if self.mode == "delete" {
                let removed=items.remove(i);
                crate::recovery::keep(&mut next,"transactions",i,removed)?;
                return Ok(next);
            }
        }
        if !matches!(self.mode.as_str(), "income" | "expense" | "transfer") {
            return Err("Choose a transaction type.".into());
        }
        let amount = whole(val(f, "amount"))?;
        if amount == 0 {
            return Err("Enter an amount greater than zero.".into());
        }
        let mut t = self.original.clone();
        if t.is_null() {
            t = json!({"id":format!("tx_{}",Utc::now().timestamp_nanos_opt().unwrap_or_default()),"item":"","reconciliation":f["reconciliation"]==true})
        }
        let old = val(&self.original, "date");
        let local_old = local(old, timezone(d));
        if old.is_empty()
            || !(local_old == f["date"]
                || local_old.len() == 10 && format!("{local_old} 00:00") == f["date"])
        {
            t["date"] = json!(timestamp(val(f, "date"), timezone(d))?)
        }
        t["kind"] = json!(self.mode);
        t["amount"] = json!(amount);
        t["account"] = json!(if f["account"] == "bank" {
            "bank"
        } else {
            "carried"
        });
        let from_bank = f["fromAccount"] == "bank";
        t["fromAccount"] = json!(if from_bank { "bank" } else { "carried" });
        t["toAccount"] = json!(if from_bank { "carried" } else { "bank" });
        t["description"] = json!(val(f, "description").trim());
        if f["paidRepair"] == true || (t["reconciliation"] == true && self.original["description"] == "Repairs already paid") {
            t["paidRepair"] = json!(true);
        }
        t["category"] = json!(category(f));
        if let Some(i) = self.index {
            items[i] = t
        } else {
            items.insert(0, t)
        }
        Ok(next)
    }
    pub fn projected(&self, d: &Value) -> Result<Balance> {
        self.change(d).map(|v| balances(&v))
    }
}
pub struct Report<'a> {
    pub list: Vec<(usize, &'a Value, String)>,
    pub sums: Balance,
}
impl State {
    pub fn selection(&self, k: &str) -> &str {
        let v = val(&self.filter, k);
        if !v.is_empty() {
            return v;
        }
        match k {
            "period" => PERIODS[0],
            "kind" => KINDS[0],
            "category" => "All categories",
            _ => "",
        }
    }
    pub fn report<'a>(&self, d: &'a Value, today: NaiveDate) -> Result<Report<'a>> {
        let range = match self.selection("period") {
            "This week" => Some((
                today - Days::new(today.weekday().num_days_from_sunday() as u64),
                today,
            )),
            "Last 30 days" => Some((today - Days::new(29), today)),
            "Last 6 months" => Some((today - Months::new(6), today)),
            "Last 12 months" => Some((today - Months::new(12), today)),
            "Custom dates" => {
                let a = date(self.selection("start"))?;
                let b = date(self.selection("end"))?;
                if b < a {
                    return Err("The end date must be on or after the start date.".into());
                }
                Some((a, b))
            }
            _ => None,
        };
        let tz = timezone(d);
        let q = self.selection("search").trim().to_lowercase();
        let mut list = vec![];
        let mut sums = Balance::default();
        for (i, t) in rows(d, "transactions").iter().enumerate() {
            if self.selection("kind") != KINDS[0] && self.selection("kind") != kind(t)
                || self.selection("category") != "All categories"
                    && self.selection("category") != category(t)
            {
                continue;
            }
            let stamp = local(val(t, "date"), tz);
            if let Some((a, b)) = range {
                if !stamp
                    .get(..10)
                    .and_then(|s| date(s).ok())
                    .is_some_and(|x| a <= x && x <= b)
                {
                    continue;
                }
            }
            if !q.is_empty()
                && !format!(
                    "{} {} {} {} {}",
                    val(t, "description"),
                    category(t),
                    val(t, "item"),
                    route(t),
                    t["amount"]
                )
                .to_lowercase()
                .contains(&q)
            {
                continue;
            }
            list.push((i, t, stamp));
            sums.apply(t)
        }
        list.sort_by(|a, b| b.2.cmp(&a.2));
        Ok(Report { list, sums })
    }
    fn act(&mut self, app: &mut App, a: Action) -> Result<Task<Msg>> {
        let top = || {
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        };
        let d = &app.reference.data;
        self.error.clear();
        if !app.store.blocked {
            app.store.notice.clear()
        }
        match a {
            History(on)=>{self.history=on;return Ok(top())}
            Month(m)=>{self.month=m.with_day(1);self.day=None;return Ok(top())}
            Day(i)=>self.day=Some(i),
            ToggleRing => self.ring_hidden = !self.ring_hidden,
            ToggleChart=>self.chart_hidden = !self.chart_hidden,
            ToggleDirection=>self.chart_income = !self.chart_income,
            Start(mode) => {
                if mode == "reconcile" && balances(d).carried.is_none() {
                    return Err("Set starting balances before reconciling carried gold.".into());
                }
                let mut form = Form::new(d, mode);
                form.review = mode == "reset";
                self.form = Some(form)
            }
            Edit(i) | Delete(i) => self.form = Some(Form::existing(d, i, matches!(a, Delete(_)))?),
            Field(k, x) => {
                if let Some(f) = &mut self.form {
                    if !f.review {
                        if k == "kind" {
                            let mode = x.to_lowercase();
                            if mode == "transfer" {
                                f.fields["category"] = json!("Transfers")
                            } else if f.mode == "transfer" {
                                f.fields["category"] = json!("Other")
                            }
                            f.mode = mode;
                        } else {
                            f.fields[k] = json!(x)
                        }
                    }
                } else {
                    self.filter[k] = json!(x);
                    self.limit = 50
                }
                return Ok(Task::none());
            }
            Reset => {
                self.filter = Value::Null;
                self.limit = 50
            }
            More => {
                self.limit = self.limit.max(50) + 50;
                return Ok(Task::none());
            }
            Leave(..) => self.leave = Some(a),
            Discard => {
                self.form = None;
                if let Some(Leave(page, id)) = self.leave.take() {
                    if let Some(id) = id {
                        if app.pocket.full.is_some(){return Ok(Task::done(Msg::Close(id)))}
                        return Ok(window::close(id));
                    }
                    if let Some(i) = page {
                        return Ok(app.update(Msg::Page(i)));
                    }
                }
            }
            Cancel => {
                self.form = None;
                self.leave = None
            }
            Back => {
                if self.leave.take().is_none() {
                    if let Some(f) = &mut self.form {
                        f.review = false
                    }
                }
            }
            Review => {
                let f = self.form.as_mut().ok_or("Open an entry first.")?;
                if f.mode == "reconcile" && f.repairs()? == 0 {
                    let diff = f.difference(d)?;
                    if diff == 0 {
                        self.form = None;
                        app.store.notice =
                            "Carried gold already matches. No transaction added.".into();
                        return Ok(top());
                    }
                    f.fields["amount"] = json!(diff.abs().to_string());
                    f.fields["description"] = json!("Carried Gold Reconciliation");
                    f.fields["reconciliation"] = json!(true);
                    if diff < 0 {
                        f.mode = "expense".into();
                        f.fields["category"] = json!("Other");
                        return Ok(top());
                    }
                    f.mode = "income".into();
                }
                f.change(d)?;
                f.review = true;
            }
            Confirm => {
                let f = self
                    .form
                    .as_ref()
                    .filter(|f| f.review)
                    .ok_or("Review the entry first.")?;
                let next = f.change(d)?;
                app.store.commit(&mut app.reference, next)?;
                if f.index.is_none() {
                    use crate::sounds::Cue;
                    let cue = match f.mode.as_str() {
                        "reconcile" => Some(Cue::Reconcile),
                        "income" if f.fields["reconciliation"] == true => Some(Cue::Reconcile),
                        "income" => Some(Cue::Income),
                        "expense" => Some(Cue::Expense),
                        "transfer" => Some(Cue::Transfer),
                        _ => None,
                    };
                    if let Some(cue) = cue {
                        crate::sounds::notify(&app.reference.data, cue)
                    }
                }
                if f.mode == "reset" {
                    self.filter = Value::Null;
                    self.limit = 50;
                }
                app.store.notice=match f.mode.as_str(){"reset"=>"Economy reset. Set new starting balances.","reconcile"=>"Carried gold reconciled and repairs recorded.","opening"=>"Starting balances saved. Transactions preserved.","delete"=>crate::recovery::HELP,_=>"Transaction saved."}.into();
                self.form = None;
                self.leave = None
            }
        }
        Ok(top())
    }
}
impl App {
    pub fn economy_update(&mut self, a: Action) -> Task<Msg> {
        if !self.store.native{return Task::none()}
        if self.page!=11 {
            if self.page!=0 || self.pocket.full.is_none() || self.pocket.draft.is_some() || self.section_hidden(11){
                return Task::none()
            }
            // Compact mode shares the ledger's transaction form, never its reset or deletion actions.
            let allowed=match &a{
                Start("income"|"expense"|"transfer"|"reconcile")=>self.economy.form.is_none(),
                Start("opening")=>self.economy.form.is_none() && opening(&self.reference.data).0.is_none(),
                Field(..)|Review|Back|Confirm|Cancel|Leave(..)|Discard=>self.economy.form.is_some(),
                _=>false,
            };
            if !allowed{return Task::none()}
        }
        let mut st = std::mem::take(&mut self.economy);
        let task = st.act(self, a).unwrap_or_else(|err| {
            st.error = err;
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        });
        self.economy = st;
        task
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};
    fn data() -> Value {
        json!({"schemaVersion":1,"settings":{"timeZone":"America/New_York"},"characters":[],"items":[{"id":"g6","type":"goal","title":"Manor Reserve","category":"Economy","target":300000}],"startingBalances":{"carried":76500,"bank":250000},"transactions":[{"id":"t1","kind":"income","category":"Guild Trader Sales","description":"Dreugh Wax","amount":12500,"date":"2026-12-18T04:30:00Z","extra":"keep"},{"id":"t2","kind":"expense","category":"Repairs","amount":1000,"account":"bank","date":"2026-12-18T05:00:00Z"},{"id":"t3","kind":"transfer","amount":35000,"fromAccount":"carried","toAccount":"bank","category":"Transfers","date":"2026-12-16"}]})
    }
    fn fresh() -> (App, PathBuf) {
        let mut a = App::default();
        let dir =
            crate::test_support::temp_dir("eco");
        a.setup = None;
        a.store = crate::store::Store::open(dir.join("workspace-v1.json"), &mut a.reference);
        a.store.start(&mut a.reference, data()).unwrap();
        let _ = a.update(Msg::Page(11));
        (a, dir)
    }
    fn send(a: &mut App, actions: impl IntoIterator<Item = Action>) {
        for x in actions {
            let _ = a.update(Msg::Economy(x));
        }
    }
    fn amount(n: &str) -> Action {
        Field("amount", n.into())
    }
    #[test]
    fn paid_repairs_and_cleanup() {
        for (actual, expected) in [(54700, 1000), (53700, 0), (53500, -200), (54000, 300)] {
            let (mut a, dir) = fresh();
            send(
                &mut a,
                [
                    Start("reconcile"),
                    amount(&actual.to_string()),
                    Field("repair", "300".into()),
                    Review,
                ],
            );
            assert_eq!(balances(&a.reference.data).carried, Some(54000));
            send(&mut a, [Confirm]);
            let d = &a.reference.data;
            assert_eq!(
                (balances(d).carried, balances(d).bank),
                (Some(actual), 284000)
            );
            let tx = rows(d, "transactions");
            assert_eq!(tx.len(), if expected == 0 { 4 } else { 5 });
            let repair = &tx[tx.len() - 4];
            assert_eq!(repair["category"], "Repairs");
            assert_eq!(repair["amount"], 300);
            if expected != 0 {
                assert_eq!(
                    tx[0]["kind"],
                    if expected > 0 { "income" } else { "expense" }
                );
            }
            let before = a.reference.data.clone();
            send(&mut a, [Start("reset"), Cancel]);
            assert_eq!(a.reference.data, before);
            send(&mut a, [Start("reset"), Confirm]);
            assert!(rows(&a.reference.data, "transactions").is_empty());
            assert_eq!(opening(&a.reference.data), (None, 0));
            assert_eq!(rows(&a.reference.data, "items").len(), 1);
            let _ = std::fs::remove_dir_all(dir);
        }
    }
    #[test]
    fn compact_transactions_share_the_ledger_and_goals(){
        use crate::pocket::Action as P;
        let (mut a,dir)=fresh();
        let _=a.update(Msg::Page(0));
        let _=a.update(Msg::Pocket(P::Enter(None,false)));
        let _=a.update(Msg::Pocket(P::Choose(2)));
        let initial=balances(&a.reference.data);
        send(&mut a,[Start("expense"),amount("0"),Review]);
        assert!(!a.economy.error.is_empty());
        send(&mut a,[Cancel,Start("income"),amount("1000"),Review,Cancel]);
        assert_eq!(balances(&a.reference.data),initial);
        for (kind,value) in [("income","1000"),("expense","100"),("transfer","20000"),("reconcile","35000")]{
            let before=balances(&a.reference.data);
            send(&mut a,[Start(kind),amount(value),Review]);
            assert!(a.economy.form.as_ref().is_some_and(|f|f.review),"{}",a.economy.error);
            assert_eq!(balances(&a.reference.data),before);
            send(&mut a,[Confirm]);
            assert!(a.economy.form.is_none() && a.pocket.full.is_some(),"{}",a.economy.error);
        }
        let d=&a.reference.data;
        let b=balances(d);
        assert_eq!((b.carried,b.bank,b.net()),(Some(35000),304000,initial.net()+1000));
        assert_eq!(rows(d,"transactions").len(),7);
        assert_eq!(d["transactions"][0]["reconciliation"],true);
        assert!(crate::tasks::completed(d,&d["items"][0]));
        let saved:Value=serde_json::from_slice(&fs::read(&a.store.path).unwrap()).unwrap();
        assert_eq!(saved["transactions"],d["transactions"]);
        send(&mut a,[Start("reset"),Confirm]);
        assert_eq!(balances(&a.reference.data),b);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn balances_goals_and_transfers() {
        let (mut a, dir) = fresh();
        let b = balances(&a.reference.data);
        assert_eq!(
            (b.carried, b.bank, b.total(), b.net()),
            (Some(54000), 284000, Some(338000), 11500)
        );
        send(&mut a, [Start("transfer"), amount("20,000"), Review]);
        assert_eq!(balances(&a.reference.data), b);
        send(&mut a, [Confirm]);
        let d = &a.reference.data;
        let n = balances(d);
        assert_eq!(
            (n.carried, n.bank, n.total(), n.net()),
            (Some(34000), 304000, b.total(), b.net())
        );
        assert!(crate::tasks::completed(d, &d["items"][0]));
        send(
            &mut a,
            [
                Edit(0),
                Field("fromAccount", "bank".into()),
                Review,
                Confirm,
            ],
        );
        let n = balances(&a.reference.data);
        assert_eq!(
            (n.carried, n.bank, n.total(), n.net()),
            (Some(74000), 264000, b.total(), b.net())
        );
        assert!(!crate::tasks::completed(
            &a.reference.data,
            &a.reference.data["items"][0]
        ));
        send(&mut a, [Delete(0), Cancel]);
        assert_eq!(balances(&a.reference.data), n);
        send(&mut a, [Delete(0), Confirm]);
        assert_eq!(balances(&a.reference.data), b);
        let mut r = crate::data::Reference {
            data: Value::Null,
            origin: String::new(),
            warning: String::new(),
        };
        let _ = crate::store::Store::open(a.store.path.clone(), &mut r);
        assert_eq!(r.data, a.reference.data);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn new_transactions_only_play_on_success() {
        use crate::sounds::{take, Cue};
        let (mut a, dir) = fresh();
        take();
        for (kind, cue) in [
            ("income", Cue::Income),
            ("expense", Cue::Expense),
            ("transfer", Cue::Transfer),
        ] {
            send(&mut a, [Start(kind), amount("5"), Review]);
            assert!(take().is_empty());
            send(&mut a, [Confirm]);
            assert_eq!(take(), [cue]);
            send(&mut a, [Edit(0), amount("6"), Review, Confirm]);
            assert!(take().is_empty());
        }
        send(&mut a, [Start("income"), amount("10"), Review, Cancel]);
        assert!(take().is_empty());
        send(&mut a, [Start("income"), amount("10"), Review]);
        fs::write(&a.store.path, b"broken").unwrap();
        send(&mut a, [Confirm]);
        assert!(take().is_empty());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn reconcile_both_directions() {
        use crate::sounds::{take, Cue};
        take();
        let (mut a, dir) = fresh();
        let v = a.reference.data.clone();
        send(&mut a, [Start("reconcile"), amount("54000"), Review]);
        assert_eq!(a.reference.data, v);
        assert!(a.economy.form.is_none());
        send(&mut a, [Start("reconcile"), amount("52000"), Review]);
        let f = a.economy.form.as_ref().unwrap();
        assert_eq!(f.mode, "expense");
        assert!(!f.review);
        assert_eq!(a.reference.data, v);
        send(&mut a, [Review, Confirm]);
        assert_eq!(balances(&a.reference.data).carried, Some(52000));
        assert_eq!(a.reference.data["transactions"][0]["reconciliation"], true);
        send(
            &mut a,
            [Start("reconcile"), amount("53001"), Review, Confirm],
        );
        assert_eq!(take(), [Cue::Expense, Cue::Reconcile]);
        assert_eq!(balances(&a.reference.data).carried, Some(53001));
        assert_eq!(a.reference.data["transactions"][0]["amount"], 1001);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn reconciled_gold_in_income_breakdown() {
        let mut data = json!({"transactions":[
            {"kind":"income","category":"Other","amount":40000},
            {"kind":"income","category":"Guild Trader Sales","amount":32550},
            {"kind":"income","category":"Loot & Rewards","amount":2545,"reconciliation":true},
            {"kind":"expense","category":"Repairs","amount":25,"paidRepair":true,"reconciliation":true},
            {"kind":"transfer","amount":72000}
        ]});
        let mut state = State::default();
        let day = Utc::now().date_naive();
        let report = state.report(&data, day).unwrap();
        let (total, parts) = by_category(&report, true);
        assert_eq!(total, 75095);
        assert_eq!(parts[2], ("Loot & Rewards".into(), 2545));
        assert_eq!(by_category(&report, false).0, 25);

        data["transactions"][2]["category"] = json!("");
        state.filter = json!({"category":"Loot & Rewards"});
        assert_eq!(by_category(&state.report(&data, day).unwrap(), true).0, 2545);
        data["transactions"][2]["category"] = json!("Other");
        state.filter = json!({"category":"Other"});
        assert_eq!(by_category(&state.report(&data, day).unwrap(), true).0, 42545);
    }

    #[test]
    fn spending_history() {
        let mut v = json!({"transactions":[
            {"kind":"expense","category":"Services & Travel","amount":60},
            {"kind":"expense","category":"Crafting & Refining","amount":20},
            {"kind":"expense","amount":5},
            {"kind":"expense","amount":15,"category":"Repairs","description":"Repairs already paid","reconciliation":true},
            {"kind":"expense","amount":111,"reconciliation":true},
            {"kind":"transfer","amount":456},{"kind":"income","amount":200}]});
        let mut st = State::default();
        let day = Utc::now().date_naive();
        let (total, parts) = by_category(&st.report(&v, day).unwrap(),false);
        assert_eq!(total, 100);
        assert_eq!(by_category(&st.report(&v, day).unwrap(),true).0,200);
        assert_eq!(parts[0], ("Outfit Station".into(),60));
        assert_eq!(parts[3], ("Uncategorized".into(),5));
        st.filter = json!({"category":"Outfit Station"});
        assert_eq!(by_category(&st.report(&v, day).unwrap(),false).0,60);
        v["transactions"][0]["category"] = json!("Wayshrine Travel");
        assert_eq!(by_category(&st.report(&v, day).unwrap(),false).0,0);
    }
    #[test]
    fn filters_and_dates() {
        let d = data();
        let today = date("2026-12-18").unwrap();
        let mut s = State::default();
        s.filter = json!({"period":"Custom dates","start":"2026-12-17","end":"2026-12-17"});
        let r = s.report(&d, today).unwrap();
        assert_eq!(r.list.len(), 1);
        assert_eq!(r.sums.net(), 12500);
        assert_eq!(r.list[0].0, 0);
        s.filter["end"] = json!("2026-12-15");
        assert!(s.report(&d, today).is_err());
        for period in &PERIODS[..5] {
            s.filter = json!({"period":period,"kind":"Income","category":"Guild Trader Sales","search":"WAX"});
            assert_eq!(s.report(&d, today).unwrap().sums.net(), 12500)
        }
        assert_eq!(balances(&d).net(), 11500);
        assert!(timestamp("2026-03-08 02:15", timezone(&d)).is_err());
        assert_eq!(
            timestamp("2026-11-01 01:00", timezone(&d)).unwrap(),
            "2026-11-01T05:00:00+00:00"
        )
    }
    #[test]
    fn starting_and_legacy() {
        let mut d = data();
        d.as_object_mut().unwrap().remove("startingBalances");
        assert_eq!(balances(&d).total(), None);
        d["goldBalance"] = json!({"amount":80000});
        let mut f = Form::new(&d, "expense");
        f.fields["amount"] = json!("400");
        let next = f.change(&d).unwrap();
        assert_eq!(balances(&next).total(), Some(79600));
        assert_eq!(next["transactions"][1], d["transactions"][0]);
        let mut f = Form::new(&d, "opening");
        f.fields["carried"] = json!("50000");
        f.fields["bank"] = json!("3000");
        let v = f.change(&d).unwrap();
        assert_eq!(v["transactions"], d["transactions"]);
        assert_eq!(balances(&v).total(), Some(64500));
        assert_eq!(v["startingGold"]["amount"], 50000);
    }
    #[test]
    fn edits_preserve_metadata_and_guard_conflicts() {
        let (mut a, dir) = fresh();
        send(&mut a, [Edit(0), amount("11400"), Review, Confirm]);
        let first = &a.reference.data["transactions"][0];
        assert_eq!(first["extra"], "keep");
        assert_eq!(first["date"], "2026-12-18T04:30:00Z");
        assert_eq!(first["id"], "t1");
        send(&mut a, [Start("expense")]);
        for bad in ["-1", "0", "1.5", "2,00", "nan", ""] {
            send(&mut a, [amount(bad), Review]);
            assert!(!a.economy.error.is_empty())
        }
        let _ = a.update(Msg::Page(0));
        assert_eq!(a.page, 11);
        send(&mut a, [Back, amount("123"), Review]);
        let mut other = a.reference.data.clone();
        other["changed"] = json!(true);
        fs::write(&a.store.path, other.to_string()).unwrap();
        send(&mut a, [Confirm]);
        assert!(a.economy.form.is_some());
        assert!(!a.economy.error.is_empty());
        assert_eq!(
            fs::read_to_string(&a.store.path).unwrap(),
            other.to_string()
        );
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn screens() {
        use iced::{Pixels, Rectangle, Renderer, Size};
        let (mut app, dir) = fresh();
        let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
            crate::typography::test_font(),
            Pixels(16.),
        ));
        for (screen, actions) in [
            ("ledger", vec![]),
            ("income", vec![Start("income"), amount("3500")]),
            ("review", vec![Review]),
            (
                "reconcile",
                vec![Cancel, Start("reconcile"), amount("50000")],
            ),
            ("transfer", vec![Cancel, Start("transfer")]),
            ("dashboard", vec![Cancel]),
        ] {
            send(&mut app, actions);
            if screen == "dashboard" {
                let _ = app.update(Msg::Page(0));
            }
            for (w, h) in [(900, 660), (1440, 900)] {
                let _ = app.update(Msg::WindowWidth(w as f32));
                let size = Size::new(w as f32, h as f32);
                let vp = iced_graphics::Viewport::with_physical_size(Size::new(w, h), 1.);
                let mut ui = iced_runtime::UserInterface::build(
                    app.view(),
                    size,
                    Default::default(),
                    &mut renderer,
                );
                ui.draw(
                    &mut renderer,
                    &crate::ui::theme(),
                    &iced_core::renderer::Style {
                        text_color: iced::color!(0xebe4d1),
                    },
                    iced_core::mouse::Cursor::Unavailable,
                );
                if let Renderer::Secondary(r) = &mut renderer {
                    let mut pm = tiny_skia::Pixmap::new(w, h).unwrap();
                    r.draw::<String>(
                        &mut pm.as_mut(),
                        &mut tiny_skia::Mask::new(w, h).unwrap(),
                        &vp,
                        &[Rectangle::with_size(size)],
                        iced::color!(0x121510),
                        &[],
                    );
                    assert!(pm.data().chunks_exact(4).any(|p| p[0] > 150));
                    if std::env::var_os("ESO_PREVIEW_PNG").is_some() {
                        for px in pm.data_mut().chunks_exact_mut(4) {
                            px.swap(0, 2)
                        }
                        pm.save_png(format!("economy-{screen}-{w}.png")).unwrap()
                    }
                }
            }
        }
        fs::remove_dir_all(dir).unwrap()
    }
}

pub struct LedgerMonth {
    pub dates:Vec<NaiveDate>,
    pub days:Vec<Balance>,
    pub opening:Option<i128>,
    pub totals:Balance,
    pub prior:Balance,
    pub purchases:Vec<usize>,
    pub undated:usize,
    pub months:Vec<NaiveDate>,
}
pub fn ledger_month(d:&Value,start:NaiveDate,today:NaiveDate)->LedgerMonth {
    let tz=timezone(d);
    let start=start.with_day(1).unwrap_or(start);
    let prior=start.checked_sub_months(Months::new(1)).unwrap_or(start);
    let dates:Vec<_>=(1..=31).filter_map(|i|start.with_day(i))
        .filter(|date| start>today || *date<=today).collect();
    let mut days=vec![Balance::default();dates.len()];
    let mut totals=Balance::default();
    let mut previous=Balance::default();
    let mut earlier=Balance::default();
    let mut purchases=vec![];
    let mut undated=0;
    let mut months=std::collections::BTreeSet::from([start,today.with_day(1).unwrap_or(today)]);
    let tx=rows(d,"transactions");
    for (i,t) in tx.iter().enumerate(){
        let stamp=local(val(t,"date"),tz);
        let Some(day)=stamp.get(..10).and_then(|s|date(s).ok()) else{undated+=1;continue};
        months.insert(day.with_day(1).unwrap_or(day));
        if day<start {
            earlier.apply(t);
            if day>=prior {previous.apply(t)}
        }else if let Some(bucket)=days.get_mut((day-start).num_days() as usize){
            bucket.apply(t);
            totals.apply(t);
            if t["kind"]=="expense" && (t["reconciliation"]!=true || t["paidRepair"]==true || t["description"]=="Repairs already paid") {
                purchases.push(i);
            }
        }
    }
    purchases.sort_by_key(|&i|std::cmp::Reverse(num(&tx[i]["amount"])));
    purchases.truncate(5);
    let (cash,bank)=opening(d);
    let opening=cash.map(|n|n+bank+earlier.net());
    let mut total=opening;
    let mut bank=bank+earlier.bank;
    for day in &mut days{
        total=total.map(|n|n+day.net());
        bank+=day.bank;
        day.bank=bank;
        day.carried=total.map(|n|n-bank);
    }
    LedgerMonth{dates,days,opening,totals,prior:previous,purchases,undated,months:months.into_iter().rev().collect()}
}

#[test]
fn month_history_rebuilds_from_edits_and_counts_reconciliation_once(){
    let mut d=json!({"settings":{"timeZone":"America/New_York"},"startingBalances":{"bank":100,"carried":500},
        "transactions":[
        {"date":"2026-12-01T03:00:00Z","kind":"expense","amount":50},
        {"date":"2026-12-01","kind":"income","reconciliation":true,"amount":200},
        {"date":"2026-12-02","kind":"transfer","fromAccount":"carried","toAccount":"bank","amount":100},
        {"date":"2026-12-04","kind":"expense","amount":75},
        {"date":"2026-12-05","kind":"expense","amount":90}]});
    let today=date("2026-12-29").unwrap();
    let m=ledger_month(&d,today,today);
    assert_eq!(m.opening,Some(550));
    assert_eq!(m.prior.expense,50);
    assert_eq!(m.totals.income,200);
    assert_eq!(m.days[1].bank,200);
    assert_eq!(m.days[1].total(),Some(750));
    assert_eq!(m.days[1].net(),0);
    assert_eq!(m.purchases,vec![4,3]);
    assert_eq!(m.days.last().unwrap().total(),balances(&d).total());
    d["transactions"][1]["amount"]=json!(300);
    let m=ledger_month(&d,today,today);
    assert_eq!(m.totals.net(),135);
    assert_eq!(m.days.last().unwrap().total(),Some(685));
    let report=State::default().report(&d,today).unwrap();
    assert_eq!(by_category(&report,true).0,300);
}
