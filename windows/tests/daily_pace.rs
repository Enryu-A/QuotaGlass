use quotaglass::{plan::{daily_pace,forecast,Quota},resets::AnnouncementScenario,sources::provider,view::planning_caption,when::{at_hour,local,HOUR,parse_iso}};
fn sample()->(f64,f64,f64){let day=local(parse_iso("2026-12-27T12:00:00Z").unwrap()).day;(at_hour(day,12),at_hour(day,0),at_hour(day+1,0)+72.*HOUR)}
fn w(left:f64,t:f64,reset:f64)->Quota{
 let mut q=Quota::new("weekly".into(),"7d",Some(100.-left),Some(reset),Some(10080),t).unwrap();
 q.plan=Some(forecast(&q,&[],t));q
}
#[test] fn target_stays_fixed_with_same_day_and_cycle() {
 let (now,start,reset)=sample();
 let mut old=w(60.,now,reset);
 let initial=daily_pace(&old,None,&[],now,None,true).unwrap();
 assert_eq!(initial.anchor_at,now);
 assert_eq!(initial.day_start,start);
 assert!((initial.target_reserve-60.*72./84.).abs()<1e-7);
 old.daily_pace=Some(initial.clone());
 let mut lower=w(48.,now+2.*HOUR,reset);
 let pace=daily_pace(&lower,Some(&old),&[],now+2.*HOUR,None,true).unwrap();
 assert_eq!(pace,initial);
 lower.daily_pace=Some(pace);
 let p=provider("codex","live",vec![lower]);
 assert!(planning_caption(&p,&p.windows[0],now+2.*HOUR).contains("超"));
}
#[test] fn history_observation_and_correction() {
 let (now,start,reset)=sample();
 let first=w(64.,start+HOUR,reset);
 let old=w(60.,now,reset);
 let baseline=daily_pace(&old,None,&[w(80.,start-1000.,reset),first.clone()],now,None,true).unwrap();
 assert_eq!(baseline.anchor_at,first.observed_at);
 let corrected=daily_pace(&old,None,&[w(69.,start+HOUR,reset),w(40.,now-2.*HOUR,reset),w(74.,now-HOUR,reset)],now,None,true).unwrap();
 assert_eq!(corrected.anchor_remaining,74.);
}
#[test] fn scenario_zero_then_rebaseline_actual_balance_on_expiry() {
 let (now,_,reset)=sample();
 let mut old=w(60.,now,reset);
 old.daily_pace=daily_pace(&old,None,&[],now,None,true);
 let s=AnnouncementScenario{at:at_hour(local(now).day+1,8),url:"test".into(),global:false,superseded:false,valid_until:now+HOUR};
 let mut later=w(58.,now+1000.,reset);
 later.daily_pace=daily_pace(&later,Some(&old),&[],now+1000.,Some(&s),true);
 assert_eq!(later.daily_pace.as_ref().unwrap().target_reserve,0.);
 assert!(later.daily_pace.as_ref().unwrap().early);
 let next=w(12.,now+2.*HOUR,reset);
 let missed=daily_pace(&next,Some(&later),&[old],now+2.*HOUR,Some(&s),true).unwrap();
 assert_eq!(missed.anchor_remaining,12.);
 assert!(!missed.early);
 assert!(missed.target_reserve>0.);
}
#[test] fn unknown_short_stale_and_next_day() {
 let (now,_,reset)=sample();
 let mut old=w(60.,now,reset);
 old.daily_pace=daily_pace(&old,None,&[],now,None,true);
 let mut short=old.clone();short.duration_minutes=Some(300);
 assert!(daily_pace(&short,None,&[],now,None,true).is_none());
 let mut unknown=old.clone();unknown.reset_unknown=true;
 assert!(daily_pace(&unknown,None,&[],now,None,true).is_none());
 assert!(daily_pace(&w(60.,now-900000.,reset),None,&[],now,None,true).is_none());
 let next=at_hour(local(now).day+1,0)+1000.;
 let later=daily_pace(&w(50.,next,reset),Some(&old),&[],next,None,true).unwrap();
 assert_eq!(later.anchor_remaining,50.);
 assert_eq!(later.day_start,next-1000.);
}
