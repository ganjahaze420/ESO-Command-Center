use super::{arr,find,val,value,Result,Value,groups};
use serde_json::json;
use std::collections::BTreeMap;

pub fn seconds(x:&str)->Option<f64>{
    let x=x.trim();
    if !x.contains(':'){return x.parse::<f64>().ok().filter(|n|n.is_finite() && *n>=0.);}
    let mut total=0.;
    for (i,part) in x.split(':').enumerate(){
        if i>2 || part.is_empty() || !part.bytes().all(|c|c.is_ascii_digit()) {return None}
        let n=part.parse::<u32>().ok()?;
        if i>0 && (part.len()!=2 || n>=60) {return None}
        total=total*60.+f64::from(n);
    }
    Some(total)
}

// Whitelist inputs so no attachment references, legacy results or record IDs leak into a repeat.
pub fn repeat(data:&Value,source:&Value,comp:bool,current:bool)->Result<Value>{
    let today=chrono::Utc::now().with_timezone(&crate::economy::timezone(data)).date_naive();
    let mut d=json!({"date":today.to_string(),"notes":"","measurements":{},"attachments":[]});
    for k in ["target","tags","conditions","companionId","companionName","customCompanionConfig",
        "playerBuildId","buildId","playerBuildSnapshot","companionBuildSnapshot"] {
        if !comp && matches!(k,"companionId"|"companionName"|"customCompanionConfig"|"companionBuildSnapshot"){continue}
        if !source[k].is_null(){d[k]=source[k].clone();}
    }
    if let Some(map)=d["conditions"].as_object_mut(){
        map.retain(|k,_| if comp {
            matches!(k.as_str(),"activity"|"difficulty"|"assistance"|"location") ||
                super::COMPANION_EXTRAS.iter().any(|f|f.0==k.as_str())
        } else {super::CONDITIONS.iter().any(|f|f.0==k.as_str())});
    }
    d["testTypes"]=json!(arr(source,"testTypes").iter()
        .filter(|t|groups(comp).iter().any(|g|Some(g.0)==t.as_str())).collect::<Vec<_>>());
    d["customMeasurements"]=json!(arr(source,"customMeasurements").iter()
        .map(|x|json!({"name":x["name"],"unit":x["unit"],"value":""})).collect::<Vec<_>>());
    if current {
        let missing="A linked build is unavailable. Repeat with the saved snapshot and select a replacement.";
        if !val(&d["playerBuildId"]).is_empty() || d["playerBuildSnapshot"].is_object(){
            let mut snap=find(arr(data,"playerBuilds"),&d["playerBuildId"]).ok_or(missing)?.clone();
            if let Some(ch)=find(arr(data,"characters"),&snap["characterId"]){
                snap["characterName"]=ch["name"].clone();
                if snap["className"].is_null(){snap["className"]=ch["className"].clone();}
            }
            d["playerBuildSnapshot"]=snap;
        }
        if comp && (!val(&d["buildId"]).is_empty() || d["companionBuildSnapshot"].is_object()){
            let c=find(arr(data,"companions"),&d["companionId"]).ok_or(missing)?;
            d["companionBuildSnapshot"]=find(arr(c,"builds"),&d["buildId"]).ok_or(missing)?.clone();
        }
    }
    Ok(d)
}

#[derive(Default)]
pub struct Metric {
    pub label:String,
    pub values:[String;2],
    pub units:[String;2],
}
impl Metric {
    pub fn numbers(&self)->Option<(f64,f64)>{
        if self.units[0]!=self.units[1] {return None}
        let parse=|s:&str| if self.units[0]=="s" { seconds(s) } else {
            s.trim().parse::<f64>().ok().filter(|n|n.is_finite() && *n>=0.)
        };
        Some((parse(&self.values[0])?,parse(&self.values[1])?))
    }
}
pub fn compare(a:&Value,b:&Value,comp:bool)->Vec<Metric>{
    let mut metrics=BTreeMap::<String,Metric>::new();
    for (i,d) in [a,b].into_iter().enumerate(){
        let mut add=|key:String,label:&str,x:String,unit:&str|{
            if x.is_empty(){return}
            let m=metrics.entry(key).or_default();
            m.label=label.to_owned();
            m.values[i]=x;
            m.units[i]=unit.to_owned();
        };
        if let Some(map)=d["measurements"].as_object(){
            for (k,e) in map {
                let (_,label,u)=groups(comp).iter().flat_map(|g|g.1).find(|f|f.0==k)
                    .copied().unwrap_or(("",k.as_str(),""));
                add(format!("field:{k}"),label,value(e),e["unit"].as_str().unwrap_or(u));
            }
        }
        let mut names=BTreeMap::new();
        for x in arr(d,"customMeasurements"){
            let name=val(&x["name"]);
            let ordinal=names.entry(name.clone()).or_insert(0);
            *ordinal+=1;
            add(format!("custom:{name}:{ordinal}"),&name,value(x),&val(&x["unit"]));
        }
    }
    metrics.into_values().collect()
}
#[test]
fn repeat_uses_only_the_selected_journal(){
    let mixed=json!({
        "testTypes":["Damage / DPS","Behavior / AI","Companion tactics","Rotation and sustain"],
        "conditions":{"difficulty":"Veteran","assistance":"Companion alone","party":"Solo","consumables":"Food","commands":"Attack"},
        "companionName":"Sharp-as-Night","companionId":"c",
        "customCompanionConfig":{"skills":"Test"},"companionBuildSnapshot":{"name":"Tank"}
    });
    let data=crate::setup::fresh();
    let player=repeat(&data,&mixed,false,false).unwrap();
    assert_eq!(player["testTypes"],json!(["Damage / DPS","Rotation and sustain"]));
    assert_eq!(player["conditions"],json!({"difficulty":"Veteran","party":"Solo","consumables":"Food"}));
    assert!(player["companionId"].is_null() && player["companionBuildSnapshot"].is_null());
    let companion=repeat(&data,&mixed,true,false).unwrap();
    assert_eq!(companion["testTypes"],json!(["Damage / DPS","Behavior / AI","Companion tactics"]));
    assert_eq!(companion["conditions"],json!({"difficulty":"Veteran","assistance":"Companion alone","commands":"Attack"}));
    assert_eq!(companion["companionId"],"c");
}
#[test]
fn comparable_units_and_blanks(){
    assert_eq!(seconds("1:02:03"),Some(3723.));
    assert_eq!(seconds("7:60"),None);
    assert_eq!(seconds("1:00:00:00"),None);
    let a=json!({"measurements":{"deaths":{"value":0},"damageDuration":{"value":"7:30"}}});
    let b=json!({"measurements":{"deaths":{"value":""},"damageDuration":{"value":420}}});
    let rows=compare(&a,&b,false);
    assert_eq!(rows[0].numbers(),Some((450.,420.)));
    assert_eq!(rows[1].numbers(),None);
    assert_eq!(rows[1].values[0],"0");
    let c=json!({"measurements":{"damageDuration":{"value":7,"unit":"min"}}});
    assert_eq!(compare(&a,&c,false)[0].numbers(),None);
}
