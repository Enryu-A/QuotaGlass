import test from 'node:test';import assert from 'node:assert/strict';
import {parseAntigravity,parseUsageStatus} from '../src/adapters.mjs';
import {primaryAntigravityWindows,antigravityEventAllowed} from '../src/antigravity-pool.mjs';
import {enrichProviders,forecast} from '../src/core.mjs';
import {strategyAdvice} from '../src/advice.mjs';
import {detectEvents} from '../src/resets.mjs';
import {spawnSync} from 'node:child_process';import fs from 'node:fs';import os from 'node:os';import path from 'node:path';
const now=Date.parse('2026-12-27T18:00:00Z'),hour=3600000;
const pools=[
 {name:'Gemini Models',buckets:[
  {id:'gemini-weekly',window:'weekly',remaining_fraction:1,reset_time:'2027-01-03T11:42:21Z'},
  {id:'gemini-5h',window:'5h',remaining_fraction:1,reset_time:'2026-12-27T21:24:08Z'}]},
 {name:'Claude and GPT models',buckets:[
  {id:'3p-weekly',window:'weekly',remaining_fraction:.5,reset_time:'2027-01-03T06:56:15Z'},
  {id:'3p-5h',window:'5h',remaining_fraction:1,reset_time:'2026-12-27T20:00:00Z'}]}];
const parse=groups=>parseAntigravity({command:{name:'usage',data:{groups}}},now);
const selected=()=>primaryAntigravityWindows(parse(pools));
const view=rows=>rows.map(w=>[w.id,w.remaining,w.resetAt]).sort();
const anti=windows=>({id:'antigravity',name:'Antigravity',status:'live',windows});

test('reported screenshot: Gemini 100/100 wins independently of group and bucket order',()=>{
 const expected=[['antigravity:Gemini Models:5h',100,Date.parse('2026-12-27T21:24:08Z')],['antigravity:Gemini Models:7d',100,Date.parse('2027-01-03T11:42:21Z')]];
 assert.deepEqual(view(selected()),expected);
 assert.deepEqual(view(primaryAntigravityWindows(parse([...pools].reverse().map(g=>({...g,buckets:[...g.buckets].reverse()}))))),expected);
 const [p]=enrichProviders([anti(parse(pools))],null,[],now);
 assert.deepEqual(view(p.windows),expected);
 assert.equal(p.windows.find(w=>w.durationMinutes===10080).plan.remaining,100);
 assert.equal(p.windows.find(w=>w.durationMinutes===10080).plan.deadline,expected[1][2]);
});
test('missing or ambiguous primary never uses another pool; duplicate equality accepted',()=>{
 const raw=parse(pools),other=parse([pools[1]]);
 assert.deepEqual(primaryAntigravityWindows(other),[]);
 const weekly=raw.find(w=>w.group==='Gemini Models'&&w.durationMinutes===10080);
 const five=raw.find(w=>w.group==='Gemini Models'&&w.durationMinutes===300);
 assert.deepEqual(view(primaryAntigravityWindows([...raw,{...weekly}])),view(selected()));
 for(const invalid of [{...weekly,remaining:75},{...weekly,resetAt:weekly.resetAt+hour}])
  assert.deepEqual(view(primaryAntigravityWindows([...raw,invalid])),view([five]));
 assert.deepEqual(view(primaryAntigravityWindows([five,...other])),view([five]));
 for(const bad of [{...weekly,resetUnknown:true},{...weekly,resetAt:NaN},{...weekly,observedAt:NaN},{...weekly,resetAt:0},{...weekly,observedAt:0}])assert.deepEqual(view(primaryAntigravityWindows([five,bad,...other])),view([five]));
 assert.deepEqual(primaryAntigravityWindows([{...weekly,group:'Gemini Pro'},{...five,group:'Gemini Flash'}]),[]);
});
test('explicit documented old aliases and formats are safe; unlabeled snapshot is not',()=>{
 const raw=parse(pools);
 const primary=raw.filter(w=>w.group==='Gemini Models');
 assert.deepEqual(view(primaryAntigravityWindows(primary.map(w=>({...w,group:' Gemini  models '})))),view(selected()));
 assert.deepEqual(view(primaryAntigravityWindows(primary.map(w=>({...w,group:'Gemini'})))),view(selected()));
 const weekly=primary.find(w=>w.durationMinutes===10080),five=primary.find(w=>w.durationMinutes===300);
 assert.deepEqual(view(primaryAntigravityWindows([weekly,{...five,group:'Gemini'}])),view([weekly]));
 const legacy=parseAntigravity({quota:{'gemini-weekly':{remaining_fraction:1,reset_in_seconds:500000},'3p-weekly':{remaining_fraction:.5,reset_in_seconds:600000}}},now);
 assert.equal(primaryAntigravityWindows(legacy)[0].remaining,100);
 const w={used_percent:0,resets_at:now+hour};
 const snap=parseUsageStatus({schema_version:1,agents:{antigravity:{available:true,updated_at:now,seven_day:w}}},now);
 assert.deepEqual(primaryAntigravityWindows(snap.antigravity.windows),[]);
 const grouped=parseUsageStatus({schema_version:1,agents:{antigravity:{available:true,updated_at:now,groups:[{name:'Gemini Models',seven_day:w},{name:'Claude and GPT models',seven_day:{...w,used_percent:50}}]}}},now);
 assert.equal(primaryAntigravityWindows(grouped.antigravity.windows)[0].remaining,100);
});
test('fresh lower-only source clears old primary; transient outage preserves only known stale primary',()=>{
 const previous={providers:[anti(parse(pools).map(w=>({...w,observedAt:now-1000})))]};
 const other=parse([pools[1]]);
 let [p]=enrichProviders([{...anti(other),primaryObservedAt:now}],previous,[],now);
 assert.deepEqual(p.windows,[]);assert.equal(p.status,'unavailable');
 const lowerOnly={providers:[p]};
 [p]=enrichProviders([{...anti(selected().map(w=>({...w,observedAt:now-6000}))),primaryObservedAt:now-6000}],lowerOnly,[],now);
 assert.deepEqual(p.windows,[]);
 [p]=enrichProviders([{...anti([]),status:'unavailable'}],previous,[],now);
 assert.equal(p.status,'stale');assert.deepEqual(view(p.windows),view(selected()));
});
test('risk, alternative and history cannot bleed from Claude/GPT pool',()=>{
 const old=parse(pools).map(w=>({...w,observedAt:now-1000}));
 const [first]=enrichProviders([anti(old)],null,[],now);
 const initial=detectEvents({providers:[first],announcements:{},now:now-1000});
 const changed=parse(pools).map(w=>w.group.startsWith('Claude')?{...w,remaining:0,used:100}:w);
 const [p]=enrichProviders([anti(changed)],{providers:[first]},old,now);
 const events=detectEvents({...initial,providers:[p],announcements:{},now});
 assert.ok(!events.events.some(e=>e.provider==='antigravity'&&['low','empty','depleting'].includes(e.kind)));
 const low={id:'codex',status:'live',windows:[{...p.windows[0],id:'codex:10080',remaining:10}]};
 assert.equal(strategyAdvice([low,p],now)[0].suggestion.provider,'antigravity');
 assert.equal(strategyAdvice([low,{...p,windows:p.windows.slice(0,1)}],now)[0].suggestion,null);
 assert.equal(antigravityEventAllowed({provider:'antigravity',kind:'low',windowId:'antigravity:Claude and GPT models:7d'}),false);
 assert.equal(antigravityEventAllowed({provider:'antigravity',kind:'natural'}),false);
 assert.equal(antigravityEventAllowed({provider:'antigravity',kind:'low',windowId:'antigravity:Gemini Models:7d'}),true);
 assert.equal(antigravityEventAllowed({provider:'antigravity',kind:'announcement'}),true);
});
test('real provider selection uses latest source, with empty explicit Gemini data authoritative',t=>{
 const home=fs.mkdtempSync(path.join(os.tmpdir(),'quota-pool-'));t.after(()=>fs.rmSync(home,{recursive:true,force:true}));
 const write=(file,data)=>{const p=path.join(home,file);fs.mkdirSync(path.dirname(p),{recursive:true});fs.writeFileSync(p,JSON.stringify(data))};
 const script=`import {readProviders} from ${JSON.stringify(new URL('../src/local.mjs',import.meta.url).href)}; console.log(JSON.stringify((await readProviders(${now},[])).find(p=>p.id==='antigravity')))`;
 const read=()=>{const r=spawnSync(process.execPath,['--input-type=module','-e',script],{env:{HOME:home,USERPROFILE:home,QUOTAGLASS_DATA_DIR:home,QUOTAGLASS_DISABLE_CODEX_RPC:'1',PATH:''},encoding:'utf8'});assert.equal(r.status,0,r.stderr);return JSON.parse(r.stdout)};
 write('antigravity-status.json',{observedAt:now-1000,windows:parse(pools).map(w=>({...w,observedAt:now-1000}))});
 assert.deepEqual(view(read().windows),view(selected()));
 write('antigravity-desktop.json',{attemptedAt:now,observedAt:now,windows:parse([pools[1]])});
 assert.deepEqual(read().windows,[]);assert.equal(read().status,'unavailable');
 write('antigravity-desktop.json',{attemptedAt:now,observedAt:now,windows:[]});
 assert.deepEqual(read().windows,[]);assert.equal(read().primaryObservedAt,now);
 write('antigravity-desktop.json',{attemptedAt:now,windows:[]});  // legacy no confirmed read
 assert.deepEqual(view(read().windows),view(selected()));
});
