import Foundation

/// A conservative reader for GitHub's public releases and expanded-assets pages.
/// Public pages omit drafts; explicitly labelled pre-releases/drafts are never candidates.
enum ReleasePages {
    private static func matches(_ pattern: String, _ value: String) -> [[String]] {
        guard let regex = try? NSRegularExpression(pattern: pattern) else { return [] }
        let ns = value as NSString
        return regex.matches(in: value, range: NSRange(location: 0, length: ns.length)).map { match in
            (0..<match.numberOfRanges).map { i in
                let r = match.range(at: i)
                return r.location == NSNotFound ? "" : ns.substring(with: r)
            }
        }
    }

    static func tags(_ html: String, repository: String) -> [String] {
        let sections = matches(#"(?s)<section\b[^>]*\bid="release-(v[0-9]+\.[0-9]+\.[0-9]+)"[^>]*>(.*?)</section>"#, html)
        return Array(Set(sections.compactMap { part -> String? in
            guard part[2].contains("href=\"/\(repository)/releases/tag/\(part[1])\""),
                  matches(#"(?i)>\s*(?:Pre-release|Draft)\s*<"#, part[2]).isEmpty else { return nil }
            return part[1]
        })).sorted { $0.compare($1, options: .numeric) == .orderedDescending }
    }

    /// Locate the exact download URL and SHA in the same list item. Missing assets
    /// are a normal platform mismatch; a matching asset with no unique digest is invalid.
    enum Digest: Equatable { case missing, invalid, found(String) }
    static func digest(_ html: String, repository: String, tag: String, asset: String) -> Digest {
        let href = "href=\"/\(repository)/releases/download/\(tag)/\(asset)\""
        let rows = matches(#"(?s)<li\b[^>]*>(.*?)</li>"#, html).filter { $0[1].contains(href) }
        if rows.isEmpty {
            let download = "href=\"/\(repository)/releases/download/\(tag)/"
            let archive = "href=\"/\(repository)/archive/refs/tags/\(tag)."
            let validListing = html.contains("<li") && html.contains("</li>") &&
                (html.contains(download) || html.contains(archive))
            return html.contains(href) || !validListing ? .invalid : .missing
        }
        guard rows.count == 1 else { return .invalid }
        let values = Set(matches(#">sha256:([0-9a-fA-F]{64})<"#, rows[0][1]).map { "sha256:" + $0[1].lowercased() })
        guard values.count == 1, let digest = values.first else { return .invalid }
        return .found(digest)
    }
}
