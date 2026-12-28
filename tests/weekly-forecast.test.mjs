import test from 'node:test';
import assert from 'node:assert/strict';
import {forecast,HOUR} from '../src/core.mjs';
import {quotaRisk,depleting} from '../src/advice.mjs';
const DAY=24*HOUR, now=Date.parse('2026-12-28T08:00:00Z');
const w=(used=2,elapsed=8*HOUR,more={})=>({id:'weekly',durationMinutes:10080,used,remaining:100-used,
 resetAt:now+7*DAY-elapsed,observedAt:now,...more});
const near=(actual,want)=>assert.ok(Math.abs(actual-want)<1e-9,`${actual} != ${want}`);
test('98% with six days sixteen hours remaining is 85% estimated at reset, not a three-day exhaustion',()=>{
 const current=w(), history=[{...current,used:0,observedAt:now-1.5*HOUR},{...current,used:1,observedAt:now-.75*HOUR}];
 const p=forecast(current,history,now);
 assert.equal(p.state,'lasts-to-reset');assert.equal(p.eta,null);near(p.dailyRate,2);near(p.projectedRemainingAtReset,98-2*160/24);
 assert.equal(Math.round(p.projectedRemainingAtReset),85);assert.equal(quotaRisk({...current,plan:p},now),0);
 assert.deepEqual(p,forecast(current,[],now));
});
test('multi-day consumption, genuine deficit and current-cycle correction',()=>{
 const current=w(60,2.5*DAY), p=forecast(current,[],now);
 near(p.dailyRate,20);near(p.projectedRemainingAtReset,-50);assert.equal(p.state,'depleting');assert.equal(p.eta,now+2*DAY);
 assert.equal(quotaRisk({...current,plan:p},now),1);
 const corrected=w(12,2.5*DAY);const q=forecast(corrected,[current],now);
 near(q.dailyRate,4);near(q.projectedRemainingAtReset,70);assert.equal(q.eta,null);
 assert.equal(quotaRisk({...corrected,plan:q},now),0);
});
test('partial cycle day is one; exact boundary, zero usage and empty are stable',()=>{
 near(forecast(w(2,.1*HOUR),[],now).dailyRate,2);
 near(forecast(w(2,DAY),[],now).dailyRate,2);
 near(forecast(w(2,DAY+1),[],now).dailyRate,1);
 const zero=forecast(w(0,0),[],now);assert.equal(zero.eta,null);assert.equal(zero.projectedRemainingAtReset,100);
 assert.equal(forecast(w(100),[],now).state,'empty');
});
test('stale, future, unknown, invalid and old model never falsely project weekly reserve',()=>{
 for(const x of [w(2,8*HOUR,{observedAt:now-15*60000}),w(2,8*HOUR,{observedAt:now+1}),
   w(2,-HOUR),w(2,8*HOUR,{resetUnknown:true}),w(2,8*HOUR,{used:3})]){
   const p=forecast(x,[],now);assert.equal(p.projectedRemainingAtReset,undefined);assert.equal(p.eta,null);
 }
 assert.equal(forecast(w(2,8*HOUR,{resetUnknown:true}),[],now).budgetToday,null);
 const old={...w(),plan:{state:'depleting',confidence:'medium',deadline:w().resetAt,eta:now+3*DAY}};
 assert.equal(depleting(old,now),false);assert.equal(quotaRisk(old,now),0);
 const risk=w(40,8*HOUR);const tentative=forecast(risk,[],now);
 assert.ok(tentative.projectedRemainingAtReset<0);assert.equal(tentative.confidence,'low');assert.equal(quotaRisk({...risk,plan:tentative},now),0);
});
