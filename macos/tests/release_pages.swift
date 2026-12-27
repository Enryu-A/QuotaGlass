import Foundation

@main struct ReleasePageChecks {
    static func main() {
        let repo = "Jay1023CN/QuotaGlass"
        let mac = "QuotaGlass-macOS-arm64.zip"
        let win = "QuotaGlass-Windows-x64.exe"
        let good = "sha256:" + String(repeating: "a", count: 64)
        let other = "sha256:" + String(repeating: "b", count: 64)
        func section(_ tag: String, _ status: String = "") -> String {
            "<section id=\"release-\(tag)\" data-release-anchor=\"release-\(tag)\"><a href=\"/\(repo)/releases/tag/\(tag)\">release</a><span>\(status)</span></section>"
        }
        func row(_ tag: String, _ asset: String, _ digest: String) -> String {
            "<li class=\"Box-row\"><a href=\"/\(repo)/releases/download/\(tag)/\(asset)\">\(asset)</a><span>\(digest)</span></li>"
        }
        let index = section("v0.6.9") + section("v0.6.10", "Latest") + section("v1.0.0", "Pre-release") +
            section("v2.0.0", "Draft") + section("v0.6.11-rc1")
        precondition(ReleasePages.tags(index, repository: repo) == ["v0.6.10","v0.6.9"])
        precondition(ReleasePages.digest(row("v0.6.10",win,other),repository:repo,tag:"v0.6.10",asset:mac) == .missing)
        precondition(ReleasePages.digest("<li>Unavailable</li>",repository:repo,tag:"v0.6.10",asset:mac) == .invalid)
        let previous = row("v0.6.9",mac,good) + row("v0.6.9",win,other)
        precondition(ReleasePages.digest(previous,repository:repo,tag:"v0.6.9",asset:mac) == .found(good))
        let bad = row("v0.6.9",mac,"") + row("v0.6.9",win,other)
        precondition(ReleasePages.digest(bad,repository:repo,tag:"v0.6.9",asset:mac) == .invalid)
        precondition(ReleasePages.digest(row("v0.6.9",mac,good+"f"),repository:repo,tag:"v0.6.9",asset:mac) == .invalid)
        precondition(ReleasePages.digest(row("v0.6.9",mac,good)+row("v0.6.9",mac,other),repository:repo,tag:"v0.6.9",asset:mac) == .invalid)
        print("Release page platform, prerelease/draft and exact digest checks passed")
    }
}
