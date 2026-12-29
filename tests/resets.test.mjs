import test from 'node:test';
import assert from 'node:assert/strict';
import { HOUR } from '../src/core.mjs';
import { parseAnnouncement, detectEvents } from '../src/resets.mjs';

const now = Date.parse('2026-12-24T09:00:00Z');
const w = (id, minutes, remaining, resetIn, budgetToday = 1) => ({ id, durationMinutes: minutes, remaining, observedAt: now, resetAt: now + resetIn * HOUR, plan: { budgetToday } });
const provider = (id, windows, extra) => ({ id, status: 'live', windows, ...extra });
const start = (p, announcements = {}) => detectEvents({ providers: [{...p,windows:p.windows.map(w=>({...w,observedAt:now-HOUR}))}], announcements, now: now - HOUR });
const kinds = (p, before, options = {}) => detectEvents({ providers: [p], announcements: {}, ...before, ...options, now }).events.map(e => e.kind);
const post = (id, type, hoursAgo, extra) => ({ latest: { id, type, at: now - hoursAgo * HOUR, ...extra }, card: null });

test('first reading and ordinary use stay quiet', () => {
  const before = start(provider('claude', [w('7d', 10080, 60, 50)]));
  assert.deepEqual(before.events, []);
  assert.deepEqual(kinds(provider('claude', [w('7d', 10080, 55, 50)]), before), []);
});

test('announced early reset carries the plan before and after', () => {
  const old = { antigravity: post('a', 'regular', 200) };
  const before = start(provider('antigravity', [w('7d', 10080, 22, 50, 4)]), old);
  const [event] = detectEvents({ providers: [provider('antigravity', [w('7d', 10080, 100, 168, 13)])], announcements: { antigravity: post('b', 'regular', 1) }, ...before, now }).events;
  assert.equal(event.kind, 'announced');
  assert.deepEqual([event.from, event.to, event.budgetFrom, event.budgetTo], [22, 100, 4, 13]);
});

test('scheduled short reset is quiet, scheduled weekly reset is not', () => {
  const short = start(provider('claude', [w('5h', 300, 10, -0.5)]));
  assert.deepEqual(kinds(provider('claude', [w('5h', 300, 100, 5)]), short), []);
  const weekly = start(provider('claude', [w('7d', 10080, 10, -0.5)]));
  assert.deepEqual(kinds(provider('claude', [w('7d', 10080, 100, 168)]), weekly), ['natural']);
});

test('reset credits: added, then used', () => {
  const at = (remaining, count) => provider('codex', [w('7d', 10080, remaining, 50)], { banked: { availableCount: count } });
  assert.deepEqual(kinds(at(20, 2), start(at(20, 1))), ['card-added']);
  assert.deepEqual(kinds(at(100, 0), start(at(20, 1))), ['card']);
});

test('an announcement alone is not a reset and is reported once', () => {
  const p = provider('codex', [w('7d', 10080, 20, 50)]);
  const announcements = { codex: post('b', 'regular', 1) };
  const seen = detectEvents({ providers: [p], announcements, ...start(p, { codex: post('a', 'regular', 200) }), now });
  assert.deepEqual(seen.events.map(e => e.kind), ['announcement']);
  assert.equal(detectEvents({ providers: [p], announcements, ...seen, now: now + HOUR }).events.length, 1);
});

test('running low, running out and an expiring credit are each said once', () => {
  const at = remaining => provider('codex', [w('7d', 10080, remaining, 50)], { bankPlan: { count: 1, expiresAt: now + 6 * HOUR }, banked: { availableCount: 1 } });
  const first = detectEvents({ providers: [at(9)], announcements: {}, ...start(provider('codex', [w('7d', 10080, 20, 50)])), now });
  assert.deepEqual(first.events.map(e => e.kind), ['low', 'card-expiring']);
  assert.deepEqual(detectEvents({ providers: [at(0)], announcements: {}, ...first, now }).events.map(e => e.kind), ['low', 'card-expiring', 'empty']);
});

test('a planned reset that is withdrawn or never lands is reported, an unreadable feed is not', () => {
  const p = provider('codex', [w('7d', 10080, 20, 50)]);
  const planned = at => detectEvents({ providers: [p], announcements: { codex: { scheduled: { at, precision:'exact' } } }, ...start(p), now: now - HOUR });
  const after = (at, scheduled) => detectEvents({ providers: [p], announcements: { codex: { scheduled } }, ...planned(at), now }).events.map(e => e.kind);
  assert.deepEqual(after(now + HOUR, null), ['scheduled', 'schedule-cancelled']);
  assert.deepEqual(after(now + HOUR, undefined), ['scheduled']);
  assert.deepEqual(after(now - 0.6 * HOUR, null), ['scheduled', 'schedule-missed']);
});

test('every status page gives its latest reset, usable credit and promised reset', () => {
  const iso = hours => new Date(now + hours * HOUR).toISOString();
  const claude = (latest, scheduled = null, previous = null) =>
    parseAnnouncement('claude', { data: { latest_reset: latest, scheduled_reset: scheduled } }, previous, now);
  const banked = { id: 'a', reset_type: 'banked', announced_at: iso(-50), usable_until: iso(20), source: { url: 'https://support.claude.com/en/articles/1' } };
  const first = claude(banked);
  assert.equal(first.card.id, 'a');
  const later = claude({ id: 'b', reset_type: 'full', announced_at: iso(-1), source: { url: 'https://x.com/ClaudeDevs/status/2' } }, {
    scheduled_for: iso(9), observed_at: iso(-1), reset_type: 'full', tweet_url: 'https://x.com/ClaudeDevs/status/3',
  }, first);
  assert.deepEqual([later.latest.id, later.latest.type, later.card.id, later.scheduled.at], ['b', 'regular', 'a', now + 9 * HOUR]);
  assert.equal(claude({ ...banked, source: { url: 'https://example.com/a' } }).latest, null);

  const post = { url: 'https://x.com/_mohansolo/status/4', announcedAt: iso(-1), expectedBy: iso(5) };
  const antigravity = extra => parseAnnouncement('antigravity', {
    latest: { id: 'x-4', timestamp: iso(-30), type: 'regular', url: post.url }, upcomingReset: { ...post, ...extra },
  }, null, now);
  assert.equal(antigravity().latest.id, 'x-4');
  assert.equal(antigravity().scheduled.at, now + 5 * HOUR);
  assert.equal(antigravity({ status: 'possible' }).scheduled, null);
  assert.equal(antigravity({ type: 'banked' }).scheduled, null);
});

test('the reset pages are asked once for refreshes that follow each other, and an unreadable one keeps its promise', async t => {
  const { readAnnouncements } = await import('../src/resets.mjs');
  const now = Date.now(), real = globalThis.fetch, asked = [];
  t.after(() => { globalThis.fetch = real; });
  const post = { id: 1, type: 'regular', announced_at: new Date(now - 60000).toISOString(), url: 'https://x.com/thsottiaux/status/1' };
  globalThis.fetch = async url => {
    asked.push(url);
    if (!url.includes('codex')) throw Error('offline');
    const data = url.endsWith('/recent') ? {revision:'v1',events:[
      {id:'1',type:'direct_reset',status:'confirmed',createdAt:post.announced_at,posts:[post]}
    ]} : {product:'codex',revision:'v1'};
    return { ok: true, json: async () => data };
  };
  const promise = { at: now + 3600000, url: 'https://x.com/antigravity/status/2' };
  const first = await readAnnouncements({ antigravity: { latest: null, card: null, scheduled: promise } }, undefined, now);
  assert.equal(asked.length, 5);
  assert.equal(first.announcedAt, now);
  assert.equal(first.announcements.codex.latest.id, '1');
  assert.deepEqual(first.announcements.antigravity.scheduled, {...promise,precision:'unknown',scenarioEligible:false,estimateAt:null});
  assert.equal(first.announcements.claude.scheduled, undefined);
  const second = await readAnnouncements(first.announcements, first.announcedAt, now + 8000);
  assert.deepEqual(second, first);
  assert.equal(asked.length, 5);
  assert.equal((await readAnnouncements(second.announcements, second.announcedAt, now + 300000)).announcedAt, now + 300000);
  assert.equal(asked.length, 9);
});

test('reset notices require a fresh individual window even when provider is marked live', () => {
 const minute=60000, id='claude:seven_day';
 const sample=(remaining,observedAt,extra={})=>({...w(id,10080,remaining,50),observedAt,...extra});
 const read=(previous,reported,at)=>detectEvents({...previous,providers:[provider('claude',reported)],announcements:{},now:at});
 // Windows permits 15–30-minute-old Claude desktop snapshots at provider level.
 // An older or up-to-60s-future window can therefore be present in a live provider.
 for(const [label,time] of [['20m old',now-20*minute],['freshness boundary',now-15*minute],['future',now+minute]]){
  let state=read({},[sample(20,now-23*minute)],now-23*minute);
  for(const delay of [0,1000,2000]){
   state=read(state,[sample(95,time)],now+delay);
   assert.deepEqual(state.events,[],label);
   assert.equal(state.baseline.claude.windows[id].remaining,20,label);
  }
  // A genuinely fresh replacement after the stale/cross-clock interruption
  // still reports the account change exactly once and advances the baseline.
  state=read(state,[sample(95,now+3000)],now+3000);
  assert.deepEqual(state.events.map(e=>e.kind),['early'],label);
  assert.equal(state.events[0].from,20);
  assert.equal(state.events[0].to,95);
  assert.equal(state.baseline.claude.windows[id].remaining,95);
  state=read(state,[sample(95,now+3000)],now+4000);
  assert.deepEqual(state.events.map(e=>e.kind),['early']);
 }
 // Different source timestamps may coexist. A stale weekly rise must not
 // overshadow an independently fresh short-window rise or block all notices.
 const short=(remaining,observedAt)=>({...sample(remaining,observedAt),id:'claude:five_hour',durationMinutes:300});
 let state=read({},[sample(20,now-23*minute),short(10,now-23*minute)],now-23*minute);
 state=read(state,[sample(95,now-20*minute),short(60,now)],now);
 assert.deepEqual(state.events.map(e=>[e.kind,e.durationMinutes,e.from,e.to]),[['early',300,10,60]]);
 assert.equal(state.baseline.claude.windows[id].remaining,20);
 // The last millisecond inside the window is still fresh.
 state=read(state,[sample(95,now-15*minute+1),short(60,now)],now);
 assert.deepEqual(state.events.map(e=>e.durationMinutes),[300,10080]);
});

test('credit state waits for a fresh account reading without losing reset attribution', () => {
 const minute=60000, id='codex:10080';
 const sample=(remaining,observedAt,extra={})=>({...w(id,10080,remaining,50),observedAt,...extra});
 const account=(windows,count)=>provider('codex',windows,{banked:{availableCount:count}});
 const other=provider('claude',[{...w('claude:seven_day',10080,60,50),observedAt:now}]);
 const read=(previous,providers,at)=>detectEvents({...previous,providers,announcements:{},now:at});
 let state=read({},[account([sample(20,now-minute)],2)],now-minute);
 // The source selector accepts up to 60s of clock skew; credit counts have
 // no separate observation time, so an all-future batch cannot consume the
 // earlier card baseline or the later refill would be mislabelled "early".
 state=read(state,[account([sample(95,now+1)],1),other],now);
 assert.deepEqual(state.events,[]);
 assert.equal(state.baseline.codex.cards,2);
 state=read(state,[account([sample(95,now+1)],1)],now+1);
 assert.deepEqual(state.events.map(e=>e.kind),['card']);
 assert.equal(state.baseline.codex.cards,1);
 state=read(state,[account([sample(95,now+1)],1)],now+2);
 assert.deepEqual(state.events.map(e=>e.kind),['card']);
 // Credit additions also need a current reading; a fresh different provider
 // is insufficient. A later independently fresh count-only change is valid.
 state=read(state,[account([sample(95,now-20*minute)],2),other],now+3);
 assert.deepEqual(state.events.map(e=>e.kind),['card']);
 assert.equal(state.baseline.codex.cards,1);
 state=read(state,[account([sample(95,now+4)],2)],now+4);
 assert.deepEqual(state.events.map(e=>e.kind),['card','card-added']);
 assert.equal(state.baseline.codex.cards,2);
 state=read(state,[account([sample(95,now+4)],2)],now+5);
 assert.deepEqual(state.events.map(e=>e.kind),['card','card-added']);
 // A separate fresh count decrease, without a quota rise, updates silently.
 state=read(state,[account([sample(94,now+6)],1)],now+6);
 assert.deepEqual(state.events.map(e=>e.kind),['card','card-added']);
 assert.equal(state.baseline.codex.cards,1);
 // The count belongs to this provider's selected batch, not any other
 // provider, and a mixed batch still has a fresh observation of the account.
 const short={...sample(90,now+7),id:'codex:300',durationMinutes:300};
 state=read(state,[account([sample(94,now-20*minute),short],2)],now+7);
 assert.deepEqual(state.events.map(e=>e.kind),['card','card-added','card-added']);
 assert.equal(state.baseline.codex.cards,2);
});

test('Codex date-only post retains the estimate range separately from the Pacific deadline', async t => {
  const {readAnnouncements} = await import('../src/resets.mjs');
  const now = Date.parse('2026-12-29T19:48:00+08:00');
  const url = 'https://x.com/thsottiaux/status/2137714741552595054';
  const event = {status:'announced',type:'direct_reset',createdAt:'2026-12-29T08:58:05+08:00',
    posts:[{url, originalText:'We will reset again tomorrow'}],
    schedule:{precision:'date',from:'2026-12-29T16:00:00+08:00',through:'2026-12-30T16:00:00+08:00'},
    estimate:{from:'2026-12-30T08:00:00+08:00',through:'2026-12-30T13:30:00+08:00'}};
  const real=globalThis.fetch;
  t.after(()=>{globalThis.fetch=real;});
  let match=true, reads=0;
  globalThis.fetch=async endpoint=>{
    if(!endpoint.includes('codex')) throw Error('offline');
    const data=endpoint.endsWith('/forecast') ? {mode:'announced',official_signal:{url:match?url:null}}
      : endpoint.endsWith('/status') ? {product:'codex',revision:'a'}
      : {revision:'a',events:[event]};
    if(endpoint.endsWith('/recent')) reads++;
    return {ok:true,json:async()=>data};
  };
  let state=await readAnnouncements({},0,now);
  const schedule=state.announcements.codex.scheduled;
  assert.equal(schedule.estimateAt,Date.parse('2026-12-30T00:00Z'));
  assert.equal(schedule.estimateThrough,Date.parse('2026-12-30T05:30Z'));
  assert.equal(schedule.at,Date.parse('2026-12-30T08:00Z'));
  assert.equal(schedule.scenarioEligible,true);
  for (const allowed of [false,true]) {
    match=allowed;
    state=await readAnnouncements(state.announcements,state.announcedAt,state.announcedAt+300000);
    assert.equal(state.announcements.codex.scheduled.scenarioEligible,allowed);
  }
  assert.equal(reads,1);
});
