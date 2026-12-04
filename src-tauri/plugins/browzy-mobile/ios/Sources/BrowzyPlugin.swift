import SwiftRs
import Tauri
import UIKit

struct OpenArgs: Decodable {
  let url: String
  let id: String
  let privateWindow: Bool?
}

struct BrowseArgs: Decodable {
  let url: String
}

class BrowzyPlugin: Plugin {
  @objc public func listBrowsers(_ invoke: Invoke) {
    DispatchQueue.main.async {
      let browsers: [JsonObject] = installedBrowsers().map { b in
        ["id": b.id, "name": b.name, "supportsPrivate": b.supportsPrivate, "icon": nil]
      }
      invoke.resolve(["browsers": browsers])
    }
  }

  @objc public func open(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(OpenArgs.self)
    guard let url = URL(string: args.url),
      let browser = knownBrowsers.first(where: { $0.id == args.id })
    else {
      invoke.reject("unknown browser or link")
      return
    }
    DispatchQueue.main.async {
      openLink(url, in: browser, privately: args.privateWindow ?? false) { opened in
        opened ? invoke.resolve() : invoke.reject("\(browser.name) did not open the link")
      }
    }
  }

  @objc public func isDefault(_ invoke: Invoke) {
    DispatchQueue.main.async {
      if #available(iOS 18.2, *), let value = try? UIApplication.shared.isDefault(.webBrowser) {
        invoke.resolve(["value": value])
      } else {
        invoke.resolve(["value": nil])
      }
    }
  }

  /// The default browser is chosen in Browzy's page in Settings.
  @objc public func requestDefault(_ invoke: Invoke) {
    DispatchQueue.main.async {
      guard let settings = URL(string: UIApplication.openSettingsURLString) else {
        invoke.reject("Settings unavailable")
        return
      }
      UIApplication.shared.open(settings, options: [:]) { _ in invoke.resolve() }
    }
  }

  @objc public func browse(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(BrowseArgs.self)
    guard let url = BrowserViewController.address(from: args.url) else {
      invoke.reject("not a web address")
      return
    }
    DispatchQueue.main.async {
      guard let host = self.manager.viewController else {
        invoke.reject("no window to show the page in")
        return
      }
      let top = host.presentedViewController ?? host
      top.present(BrowserViewController(url: url), animated: true)
      invoke.resolve()
    }
  }
}

@_cdecl("init_plugin_browzy")
func initPlugin() -> Plugin {
  return BrowzyPlugin()
}
