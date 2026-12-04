import UIKit

/// A browser Browzy can hand a link to. iOS has no way to ask which apps are
/// browsers, so each one is found through the URL scheme it documents.
struct KnownBrowser {
  let id: String
  let name: String
  /// Checked with canOpenURL; listed under LSApplicationQueriesSchemes.
  let probe: String
  let supportsPrivate: Bool
  let link: (URL, Bool) -> URL?
}

private func encoded(_ url: URL) -> String {
  var allowed = CharacterSet.urlQueryAllowed
  allowed.remove(charactersIn: "&=?#+")
  return url.absoluteString.addingPercentEncoding(withAllowedCharacters: allowed) ?? ""
}

private func openURL(_ scheme: String) -> (URL, Bool) -> URL? {
  return { url, privately in
    URL(string: "\(scheme)://open-url?url=\(encoded(url))\(privately ? "&private=true" : "")")
  }
}

let knownBrowsers: [KnownBrowser] = [
  KnownBrowser(
    id: "chrome", name: "Chrome", probe: "googlechrome://", supportsPrivate: false,
    link: { url, _ in
      // Chrome swaps http and https for its own schemes.
      guard var parts = URLComponents(url: url, resolvingAgainstBaseURL: false) else { return nil }
      parts.scheme = url.scheme == "http" ? "googlechrome" : "googlechromes"
      return parts.url
    }),
  KnownBrowser(
    id: "firefox", name: "Firefox", probe: "firefox://", supportsPrivate: true,
    link: openURL("firefox")),
  KnownBrowser(
    id: "brave", name: "Brave", probe: "brave://", supportsPrivate: true, link: openURL("brave")),
  KnownBrowser(
    id: "edge", name: "Edge", probe: "microsoft-edge-https://", supportsPrivate: false,
    link: { url, _ in URL(string: "microsoft-edge-\(url.absoluteString)") }),
]

func installedBrowsers() -> [KnownBrowser] {
  knownBrowsers.filter { browser in
    guard let probe = URL(string: browser.probe) else { return false }
    return UIApplication.shared.canOpenURL(probe)
  }
}

func openLink(_ url: URL, in browser: KnownBrowser, privately: Bool, done: @escaping (Bool) -> Void) {
  guard let target = browser.link(url, privately) else {
    done(false)
    return
  }
  UIApplication.shared.open(target, options: [:], completionHandler: done)
}
