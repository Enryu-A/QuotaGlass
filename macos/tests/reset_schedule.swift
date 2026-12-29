import Foundation

// Pure synthetic fixtures; no account or actual quota access.
@main struct ResetScheduleHarness {
    static func main() throws {
        let now = ISO8601DateFormatter().date(from:"2027-01-01T00:00:00Z")!.timeIntervalSince1970*1000
        let hour = 3600000.0
        var utc = Calendar(identifier:.gregorian); utc.timeZone = TimeZone(secondsFromGMT:0)!
        func window(_ id:String, _ hours:Double, _ period:Int, observation:Double?=nil, unknown:Bool=false, group:String?=nil)->[String:Any] {
            var w:[String:Any] = ["id":id,"label":"window","remaining":50,"resetAt":now+hours*hour,"observedAt":observation ?? now,"durationMinutes":period,"resetUnknown":unknown]
            if let group {w["group"] = group}; return w
        }
        func provider(_ id:String,_ rows:[[String:Any]],status:String="live",global:Bool?=nil,at:Double=2,expires:Double=0.2, superseded:Bool=false,exact:Bool?=true)throws->Provider {
            var p:[String:Any] = ["id":id,"name":id,"status":status,"windows":rows,"bankPlan":["count":1,"plannedAt":now+1000]]
            if let global {
                var scenario: [String:Any] = ["at":now+at*hour,"validUntil":now+expires*hour,"global":global,"superseded":superseded]
                if let exact { scenario["exact"] = exact }
                p["announcementScenario"] = scenario
            }
            return try JSONDecoder().decode(Provider.self,from:JSONSerialization.data(withJSONObject:p))
        }
        let week=window("w",48,10080), short=window("h",10.5,300)
        let codex=try provider("codex",[week],global:true,at:8)
        let claude=try provider("claude",[week,short])
        let anti=try provider("antigravity",[window("lower",1,300,group:"Claude and GPT models"),window("upper",18,300,group:"Gemini Models")])
        precondition(upcomingReset(codex,now:now,calendar:utc)?.label=="Codex 预计8:00")
        precondition(upcomingReset(claude,now:now,calendar:utc)?.label=="Claude 10:30")
        precondition(upcomingReset(anti.primaryScoped(now:now),now:now,calendar:utc)?.at==now+18*hour)
        let visible=[anti,claude,codex].map{Reading($0,event:nil,now:now)}
        let labels=resetSchedule(visible)
        precondition(labels.count==2 && labels[0].hasPrefix("Codex 预计") && labels[1].hasPrefix("Claude "))
        precondition(resetSchedule([visible[0]]).isEmpty)
        for p in [try provider("codex",[week],global:false),try provider("codex",[week],global:true,expires:0),try provider("codex",[week],global:true,superseded:true),try provider("codex",[week],global:true,exact:nil),try provider("codex",[week],global:true,exact:false)] {
            precondition(upcomingReset(p,now:now,calendar:utc)?.at==now+48*hour)
        }
        let earlyShort=try provider("codex",[week,window("h",1,300)],global:true)
        precondition(upcomingReset(earlyShort,now:now)?.estimated==false)
        for p in [try provider("codex",[week],status:"stale"),try provider("codex",[window("w",24,10080,observation:now-900000)]),try provider("codex",[window("w",24,10080,observation:now+1)]),try provider("codex",[window("w",24,10080,unknown:true)]),try provider("codex",[window("w",0,10080)])] {
            precondition(upcomingReset(p,now:now)==nil)
        }
        precondition(codex.windows[0].remaining==50 && codex.windows[0].resetAt==now+48*hour)
        var full = window("full",1,300); full["remaining"] = 100
        let weekOnly = try provider("codex",[full,week])
        precondition(upcomingReset(weekOnly,now:now)?.at == now+48*hour)
        let allFull = try provider("codex",[full])
        precondition(upcomingReset(allFull,now:now)==nil)
        var by=try provider("codex",[week]); by.scheduledReset=now+16*hour
        by.scheduledResetPrecision="by"; by.scheduledResetEstimate=now+8*hour
        precondition(upcomingReset(by,now:now,calendar:utc)?.at==now+48*hour)
        let byReading=Reading(by,event:nil,now:now)
        precondition(byReading.notes.contains { if case .note("常规重置", _) = $0 {return true}; return false })
        precondition(byReading.notes.contains { if case .note("预计重置", let text) = $0 {return text.hasSuffix("（推算）")}; return false })
        precondition(byReading.dial.hands[0].caption.hasPrefix("预计"))
        by.scheduledResetPrecision=nil
        let legacyReading=Reading(by,event:nil,now:now)
        precondition(legacyReading.notes.contains { if case .note("预计重置", "时间未定") = $0 {return true}; return false })
        precondition(!legacyReading.dial.hands[0].caption.hasPrefix("预计"))
        print("Reset schedule, precision, confirmed account deadline and compact caption checks passed")
    }
}
