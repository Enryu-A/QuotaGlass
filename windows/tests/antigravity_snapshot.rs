//! Shared cross-platform usage snapshot contract fixtures, independent of device/account.
use quotaglass::sources::{parse_usage_status,primary_antigravity};
use serde_json::{json,Value};
#[test]
fn antigravity_snapshot_parity(){
    let cases:Value=serde_json::from_str(include_str!("../../tests/antigravity-snapshot.json")).unwrap();
    let now=cases["now"].as_f64().unwrap();
    for c in cases["cases"].as_array().unwrap(){
        let p=parse_usage_status(&c["raw"],now);
        let rows=p.get("antigravity").map(|p|primary_antigravity(&p.windows)).unwrap_or_default();
        let mut got:Vec<_>=rows.iter().map(|w|json!({"id":w.id,"remaining":w.remaining,"resetAt":w.reset_at,"observedAt":w.observed_at})).collect();
        got.sort_by(|a,b|a["id"].as_str().cmp(&b["id"].as_str()));
        let mut expected=c["windows"].as_array().unwrap().clone();
        expected.sort_by(|a,b|a["id"].as_str().cmp(&b["id"].as_str()));
        assert_eq!(got.len(),expected.len(),"{}",c["name"]);
        for (a,b) in got.iter().zip(&expected){
            assert_eq!(a["id"],b["id"],"{}",c["name"]);
            for k in ["remaining","resetAt","observedAt"]{assert_eq!(a[k].as_f64(),b[k].as_f64(),"{} {k}",c["name"]);}
        }
        assert_eq!(p.get("antigravity").map(|p|p.status.as_str()).unwrap_or("unavailable"),c["status"].as_str().unwrap(),"{}",c["name"]);
        for id in ["codex","claude"]{assert_eq!(p.get(id).map(|p|p.windows.len()).unwrap_or(0),c[id].as_u64().unwrap() as usize,"{} {id}",c["name"]);}
    }
}
