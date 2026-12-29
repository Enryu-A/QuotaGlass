import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {parseAnnouncement,announcementScenario,detectEvents,readAnnouncements} from '../src/resets.mjs';
import {forecast,dailyPace,HOUR} from '../src/core.mjs';
import {planningRisk} from '../src/advice.mjs';
const cases=JSON.parse(readFileSync(new URL('./reset-timing-cases.json',import.meta.url)));
const ts=Date.parse;
for(const c of cases)test('announcement precision: '+c.name,()=>{
 const now=ts(c.now);const s=parseAnnouncement('codex',c.body,null,now).scheduled;
 if(c.absent){assert.equal(s,null);return;}
 assert.equal(s.precision,c.precision);assert.equal(s.estimateAt,c.estimate==null?null:ts(c.estimate));
 assert.equal(s.scenarioEligible,c.scenario);
});
const shot=cases[0], now=ts(shot.now), resetAt=ts('2027-01-05T00:10:45Z');
const w={id:'codex:10080',durationMinutes:10080,remaining:96,used:4,resetAt,observedAt:now};
const p={id:'codex',status:'live',windows:[w]};
const actual=parseAnnouncement('codex',shot.body,null,now).scheduled;
test('actual announcement and local dates; estimated horizon cannot release quota',()=>{
 const scenario=announcementScenario(p,actual,null,now);
 assert.equal(actual.at,ts('2026-12-30T08:00Z'));assert.equal(actual.estimateAt,ts('2026-12-30T00:00Z'));
 assert.equal(scenario.exact,false);assert.equal(scenario.validUntil,0);
 const pace=dailyPace(w,null,[],now,scenario,true);
 assert.equal(pace.horizon,resetAt);assert.equal(pace.early,false);assert.equal(w.resetAt,resetAt);assert.equal(w.remaining,96);
 assert.ok(Math.abs(pace.targetReserve-96*6/7)<1e-9);assert.ok(Math.abs(forecast(w,[],now).budgetToday-96/7)<1e-9);
 const fmt=new Intl.DateTimeFormat('en-US',{timeZone:process.env.TZ||'UTC',month:'numeric',day:'numeric',hour:'numeric',minute:'numeric',hourCycle:'h23'});
 const expected={'Asia/Shanghai':'12/30, 08:00','America/Los_Angeles':'12/29, 16:00','UTC':'12/30, 00:00'};
 if(expected[process.env.TZ])assert.equal(fmt.format(actual.estimateAt),expected[process.env.TZ]);
 console.log(process.env.TZ,fmt.format(actual.estimateAt),fmt.format(resetAt),'reserve',pace.targetReserve);
 const mock={...w,plan:{state:'depleting',confidence:'medium',dailyRate:30,projectedRemainingAtReset:-10,deadline:resetAt,eta:actual.at+HOUR}};
 assert.equal(planningRisk({...p,announcementScenario:{...scenario,global:true,validUntil:now+10000}},mock,now),1);
});
test('old cached precise-looking event and old early budget cannot be reactivated',async t=>{
 const old={at:actual.at,url:actual.url,checkedAt:now,scenarioEligible:true,global:true};
 const cached={at:actual.at,global:true,validUntil:now+10000,superseded:false};
 assert.equal(announcementScenario(p,old,null,now),null);
 assert.equal(dailyPace(w,null,[],now,cached,true).early,false);
 const original=globalThis.fetch;t.after(()=>{globalThis.fetch=original;});globalThis.fetch=async()=>{throw Error('offline');};
 const kept=(await readAnnouncements({codex:{scheduled:old}},now-1000,now)).announcements.codex.scheduled;
 assert.equal(kept.precision,'unknown');assert.equal(kept.scenarioEligible,false);
 const events=detectEvents({providers:[p],baseline:{codex:{windows:{},scheduled:actual.at}},events:[],announcements:{codex:{scheduled:null}},now:actual.at+HOUR});
 assert.ok(!events.events.some(e=>['schedule-missed','schedule-cancelled'].includes(e.kind)));
});
test('by estimate does not emit missed, cancellation one time, actual confirmed reset supersedes',()=>{
 const before=detectEvents({providers:[p],announcements:{codex:{scheduled:actual}},now});
 const delayed=detectEvents({...before,providers:[p],announcements:{},now:actual.at+HOUR});
 assert.ok(!delayed.events.some(e=>e.kind==='schedule-missed'));
 const canceled=detectEvents({...before,providers:[p],announcements:{codex:{scheduled:null}},now:now+1000});
 assert.equal(canceled.events.filter(e=>e.kind==='schedule-cancelled').length,1);
 const first={...p,scheduledReset:actual.at,announcementScenario:announcementScenario(p,actual,null,now)};
 const changed={...p,windows:[{...w,remaining:100,used:0,observedAt:now+1000,resetAt:resetAt+HOUR}]};
 const result=announcementScenario(changed,actual,first,now+1000);
 assert.ok(result.superseded);assert.equal(result.exact,false);assert.equal(result.validUntil,0);
 assert.ok(announcementScenario(changed,actual,{...changed,scheduledReset:actual.at,announcementScenario:result},now+2000).superseded);
});
