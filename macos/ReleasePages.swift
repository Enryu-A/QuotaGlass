import Foundation

/// Compare the original three-part versions numerically, while requiring a real
/// calendar date for every public date-based release. Older releases stay valid.
struct ReleaseVersion: Comparable {
    let parts: [UInt32]

    init?(_ text: String) {
        let raw = text.split(separator: ".", omittingEmptySubsequences: false)
        guard raw.count == 3, raw.allSatisfy({ !$0.isEmpty && $0.utf8.allSatisfy { (48...57).contains($0) } }) else { return nil }
        let values = raw.compactMap { UInt32($0) }
        guard values.count == 3 else { return nil }
        if values[0] >= 2026 {
            guard raw[0].count == 4, raw[1].count == 4, values[2] > 0,
                  String(values[2]) == raw[2] else { return nil }
            let year = Int(values[0]), month = Int(values[1] / 100), day = Int(values[1] % 100)
            let leap = year.isMultiple(of: 400) || (year.isMultiple(of: 4) && !year.isMultiple(of: 100))
            let days = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
            guard (1...12).contains(month), (1...days[month - 1]).contains(day) else { return nil }
        } else if raw.enumerated().contains(where: { String(values[$0.offset]) != $0.element }) {
            return nil
        }
        parts = values
    }

    static func < (lhs: ReleaseVersion, rhs: ReleaseVersion) -> Bool {
        lhs.parts.lexicographicallyPrecedes(rhs.parts)
    }
}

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
            guard ReleaseVersion(String(part[1].dropFirst())) != nil,
                  part[2].contains("href=\"/\(repository)/releases/tag/\(part[1])\""),
                  matches(#"(?i)>\s*(?:Pre-release|Draft)\s*<"#, part[2]).isEmpty else { return nil }
            return part[1]
        })).sorted {
            guard let left = ReleaseVersion(String($0.dropFirst())), let right = ReleaseVersion(String($1.dropFirst())) else { return false }
            return left > right
        }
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
