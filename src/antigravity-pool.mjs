// The Antigravity dial describes the first, Gemini Models quota pool, not the
// minimum of unrelated model pools. Never infer a pool from an unlabelled window.
const primary='Gemini Models';
const normalize=x=>typeof x==='string'?x.trim().replace(/\s+/g,' ').toLowerCase():'';
const groupOf=w=>{
 const group=normalize(w?.group);
 if(group)return group;
 const id=typeof w?.id==='string'?w.id.match(/^antigravity:(Gemini Models|Gemini):(5h|7d)$/i):null;
 return normalize(id?.[1]);
};
export function geminiWindowId(id) {
 return typeof id==='string' && /^antigravity:Gemini(?: Models)?:(?:5h|7d)$/i.test(id);
}
export function primaryAntigravityWindows(windows) {
 const rows=Array.isArray(windows)?windows:[];
 const exact=rows.filter(w=>groupOf(w)==='gemini models');
 const approved=exact.length?exact:rows.filter(w=>groupOf(w)==='gemini');
 const selected=[];
 for(const duration of [10080,300]) {
  const candidates=approved.filter(w=>w.durationMinutes===duration &&
   Number.isFinite(w.remaining)&&w.remaining>=0&&w.remaining<=100 &&
   !w.resetUnknown&&Number.isFinite(w.resetAt)&&w.resetAt>0&&Number.isFinite(w.observedAt)&&w.observedAt>0);
  if(!candidates.length)continue;
  const first=candidates[0];
  // A conflicting duplicate is not a reason to choose the tighter or first row.
  if(candidates.some(w=>w.remaining!==first.remaining||w.resetAt!==first.resetAt))continue;
  const w=candidates.reduce((a,b)=>b.observedAt>a.observedAt?b:a);
  const label=duration===10080?'7d':'5h';
  selected.push({...w,id:`antigravity:${primary}:${label}`,label,group:primary,used:100-w.remaining});
 }
 // Preserve source order when possible (the provider uses duration, not order).
 return selected.sort((a,b)=>approved.findIndex(w=>w.durationMinutes===a.durationMinutes)-
  approved.findIndex(w=>w.durationMinutes===b.durationMinutes));
}
export function antigravityQuotaResponse(obj) {
 if(obj?.quota && typeof obj.quota==='object' && !Array.isArray(obj.quota))return true;
 let raw=obj?.command?.name==='usage'?obj.command.data:(obj?.response??obj?.result??obj);
 if(typeof raw==='string'){try{raw=JSON.parse(raw)}catch{return false}}
 return Array.isArray(raw)||['groups','quotas','limits','quotaLimits'].some(k=>Array.isArray(raw?.[k]));
}
export function antigravityEventAllowed(event) {
 if(event?.provider!=='antigravity')return true;
 // Public provider announcements are independent of an individual account pool.
 if(['announcement','scheduled','schedule-missed','schedule-cancelled','card-announced','public-card-expiring'].includes(event.kind))return true;
 return geminiWindowId(event.windowId);
}
