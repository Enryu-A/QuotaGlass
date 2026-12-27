import Foundation
@main struct AntigravityPoolChecks {
    static func main() throws {
        let now=Date().timeIntervalSince1970*1000
        func quota(_ name:String,_ minutes:Int,_ left:Double,_ reset:Double) -> [String:Any] {
            let label=minutes==300 ? "5h" : "7d"
            return ["id":"antigravity:\(name):\(label)","group":name,"remaining":left,"label":label,
                    "durationMinutes":minutes,"resetAt":reset,"observedAt":now,
                    "plan":["state":"measuring","budgetToday":17,"deadline":reset]]
        }
        let week=now+6*86400000, five=now+3*3600000
        let a=quota("Gemini Models",10080,100,week), b=quota("Gemini Models",300,100,five)
        let c=quota("Claude and GPT models",10080,50,week-3600000), d=quota("Claude and GPT models",300,1,five-60000)
        func snapshot(_ windows:[[String:Any]], events:[[String:Any]]=[])->Snapshot {
            let data:[String:Any]=["updatedAt":now,"providers":[["id":"antigravity","name":"Antigravity","status":"live","windows":windows]],"events":events]
            return try! JSONDecoder().decode(Snapshot.self,from:JSONSerialization.data(withJSONObject:data))
        }
        let oldEvent:[String:Any]=["id":"bad","provider":"antigravity","kind":"low","at":now-1,"durationMinutes":10080,
                                  "windowId":"antigravity:Claude and GPT models:7d","windowResetAt":week-3600000,"left":1,"resetAt":week-3600000]
        for rows in [[a,b,c,d],[d,c,b,a]] {
            let state=snapshot(rows,events:[oldEvent]).primaryScoped(now:now)
            let p=state.providers[0]
            let reading=Reading(p,event:nil,now:now)
            precondition(p.windows.count==2 && p.windows.allSatisfy{$0.remaining==100})
            precondition(reading.dial.tightest.remaining==100)
            precondition(p.windows.first{$0.durationMinutes==10080}?.resetAt==week)
            precondition(state.events?.isEmpty==true)
            precondition(snapshot(rows,events:[oldEvent]).currentNotice(snapshot(rows,events:[oldEvent]).events![0],now:now)==nil)
        }
        let missing=snapshot([c,d]).primaryScoped(now:now).providers[0]
        precondition(missing.windows.isEmpty && missing.status=="unavailable")
        let none=Reading(missing,event:nil,now:now)
        precondition(none.dial.tightest.remaining==nil && none.dial.tightest.value=="—")
        let one=Reading(snapshot([b,c]).providers[0],event:nil,now:now)
        precondition(one.dial.hands.count==1 && one.dial.tightest.remaining==100)
        let conflict=snapshot([a,b,quota("Gemini Models",10080,75,week+5000),c]).primaryScoped(now:now).providers[0]
        precondition(conflict.windows.count==1 && conflict.windows[0].durationMinutes==300)
        let legacy=snapshot([quota("Gemini",10080,100,week),c]).primaryScoped(now:now).providers[0]
        precondition(legacy.windows.count==1 && legacy.windows[0].remaining==100)
        var unknown = b; unknown["resetUnknown"] = true
        var noObservation = b; noObservation.removeValue(forKey: "observedAt")
        for bad in [unknown,noObservation] {
            let clean=snapshot([a,bad,c,d]).primaryScoped(now:now).providers[0]
            precondition(clean.windows.count==1 && clean.windows[0].durationMinutes==10080)
        }
        var stale = a; stale["observedAt"]=now-16*60000
        precondition(snapshot([stale,b,c,d]).primaryScoped(now:now).providers[0].status=="stale")
        print("Antigravity real upper pool 100/100, wrong pool, ordering, legacy, duplicate and old notification checks passed")
    }
}
