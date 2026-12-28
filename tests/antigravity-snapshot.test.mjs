import {test} from 'node:test';import assert from 'node:assert/strict';
import fs from 'node:fs';import os from 'node:os';import path from 'node:path';import {spawnSync} from 'node:child_process';
import {parseUsageStatus} from '../src/adapters.mjs';
import {primaryAntigravityWindows} from '../src/antigravity-pool.mjs';
const {now,cases}=JSON.parse(fs.readFileSync(new URL('./antigravity-snapshot.json',import.meta.url),'utf8'));
const project=rows=>rows.map(({id,remaining,resetAt,observedAt})=>({id,remaining,resetAt,observedAt})).sort((a,b)=>a.id.localeCompare(b.id));
for(const c of cases)test(`usage snapshot: ${c.name}`,()=>{
 const out=parseUsageStatus(c.raw,now);
 assert.deepEqual(project(primaryAntigravityWindows(out.antigravity?.windows)),project(c.windows));
 assert.equal(out.antigravity?.status??'unavailable',c.status);
 assert.equal(out.codex?.windows.length??0,c.codex);assert.equal(out.claude?.windows.length??0,c.claude);
});
test('usage snapshot source selection preserves countdown and stale weekly',t=>{
 const home=fs.mkdtempSync(path.join(os.tmpdir(),'quota-countdown-'));t.after(()=>fs.rmSync(home,{recursive:true,force:true}));
 const write=(file,data)=>{const p=path.join(home,file);fs.mkdirSync(path.dirname(p),{recursive:true});fs.writeFileSync(p,JSON.stringify(data))};
 write('.usage/agy_quota_cache.json',{fetched_at:(now-600000)/1000,groups:[{name:'Gemini Models',five_hour:{remaining_percent:40,resets_at:(now+3600000)/1000}}]});
 write('.usage/quota_snapshot.json',cases[0].raw);
 const script=`import {readProviders} from ${JSON.stringify(new URL('../src/local.mjs',import.meta.url).href)}; console.log(JSON.stringify((await readProviders(${now},[])).find(p=>p.id==='antigravity')))`;
 const r=spawnSync(process.execPath,['--input-type=module','-e',script],{env:{HOME:home,USERPROFILE:home,QUOTAGLASS_DATA_DIR:home,QUOTAGLASS_DISABLE_CODEX_RPC:'1',PATH:''},encoding:'utf8'});
 assert.equal(r.status,0,r.stderr);const p=JSON.parse(r.stdout);
 assert.deepEqual(project(p.windows),project(cases[0].windows));assert.equal(p.status,'stale');
});
