use quotaglass::{plan::{Quota,forecast,daily_pace},resets::{parse_announcement,announcement_scenario,keep_announcement,Provider,Feed},when::parse_iso,view::{announcement_clock,planning_caption}};
use serde_json::{json,Value};
fn t(s:&str)->f64{parse_iso(s).unwrap()}
fn cases()->Vec<Value>{serde_json::from_str(include_str!("../../tests/reset-timing-cases.json")).unwrap()}
#[test]
fn same_public_precision_cases_as_js(){
 for c in cases(){
  let n=t(c["now"].as_str().unwrap());
  let s=parse_announcement("codex",&c["body"],None,n).scheduled.flatten();
  if c["absent"]==true {assert!(s.is_none(),"{}",c["name"]);continue;}
  let s=s.unwrap();assert_eq!(s.precision.as_deref(),c["precision"].as_str(),"{}",c["name"]);
  assert_eq!(s.estimate_at,c["estimate"].as_str().map(t),"{}",c["name"]);
  assert_eq!(s.scenario_eligible,c["scenario"].as_bool().unwrap(),"{}",c["name"]);
 }
}
#[test]
fn actual_estimate_does_not_release_account_budget_and_legacy_caches_are_downgraded(){
 let c=&cases()[0];let now=t(c["now"].as_str().unwrap());let reset=t("2027-01-05T00:10:45Z");
 let s=parse_announcement("codex",&c["body"],None,now).scheduled.flatten().unwrap();
 let mut w=Quota::new("codex:10080".into(),"7d",Some(4.),Some(reset),Some(10080),now).unwrap();w.plan=Some(forecast(&w,&[],now));
 let mut p=Provider{id:"codex".into(),name:"Codex".into(),status:"live".into(),windows:vec![w.clone()],scheduled_reset:Some(s.at),scheduled_reset_precision:s.precision.clone(),scheduled_reset_estimate:s.estimate_at,..Default::default()};
 let hint=announcement_scenario(&p,Some(&s),None,now).unwrap();assert!(!hint.exact);assert_eq!(hint.valid_until,0.);
 let pace=daily_pace(&w,None,&[],now,Some(&hint),true).unwrap();
 assert!(!pace.early);assert_eq!(pace.horizon,reset);assert_eq!(w.reset_at,reset);assert_eq!(w.remaining,96.);
 assert!((pace.target_reserve-96.*6./7.).abs()<1e-9);assert_eq!(w.budget(),Some(96./7.));
 p.announcement_scenario=Some(hint);
 assert!(planning_caption(&p,&w,now).starts_with("预计"));assert!(!announcement_clock(s.at,s.precision.as_deref(),s.estimate_at,now).contains("时间未定"));
 let legacy:Feed=serde_json::from_value(json!({"scheduled":{"at":s.at,"url":s.url,"checkedAt":now,"scenarioEligible":true,"global":true}})).unwrap();
 assert!(announcement_scenario(&p,legacy.scheduled.as_ref().unwrap().as_ref(),None,now).is_none());
 let retained=keep_announcement(Some(&legacy),now).scheduled.flatten().unwrap();assert_eq!(retained.precision.as_deref(),Some("unknown"));assert!(!retained.scenario_eligible);
 assert_eq!(announcement_clock(s.at,None,None,now),"时间未定");
 let changed=Provider{windows:vec![Quota{remaining:100.,used:0.,reset_at:reset+3600000.,observed_at:now+1000.,..w}],..p.clone()};
 assert!(announcement_scenario(&changed,Some(&s),Some(&p),now+1000.).unwrap().superseded);
}
