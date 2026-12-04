import UIKit
import WebKit

/// Browzy's own browser on iOS. Apple only lets an app be the default
/// browser if it shows the page itself, so links open here first; "Open in"
/// hands the page to another browser.
final class BrowserViewController: UIViewController, WKNavigationDelegate, UITextFieldDelegate {
  private let webView = WKWebView(frame: .zero, configuration: WKWebViewConfiguration())
  private let address = UITextField()
  private let toolbar = UIToolbar()
  private var back: UIBarButtonItem!
  private var forward: UIBarButtonItem!
  private let start: URL

  init(url: URL) {
    start = url
    super.init(nibName: nil, bundle: nil)
    modalPresentationStyle = .fullScreen
  }

  required init?(coder: NSCoder) {
    fatalError("not used")
  }

  override func viewDidLoad() {
    super.viewDidLoad()
    view.backgroundColor = UIColor(red: 0.08, green: 0.16, blue: 0.22, alpha: 1)

    address.borderStyle = .roundedRect
    address.keyboardType = .URL
    address.autocapitalizationType = .none
    address.autocorrectionType = .no
    address.returnKeyType = .go
    address.clearButtonMode = .whileEditing
    address.delegate = self
    address.text = start.absoluteString

    let done = UIButton(type: .system)
    done.setTitle("Done", for: .normal)
    done.tintColor = UIColor(red: 0.79, green: 0.63, blue: 0.29, alpha: 1)
    done.addTarget(self, action: #selector(close), for: .touchUpInside)

    let bar = UIStackView(arrangedSubviews: [address, done])
    bar.spacing = 10
    bar.alignment = .center

    back = UIBarButtonItem(image: UIImage(systemName: "chevron.backward"), style: .plain, target: self, action: #selector(goBack))
    forward = UIBarButtonItem(image: UIImage(systemName: "chevron.forward"), style: .plain, target: self, action: #selector(goForward))
    let reload = UIBarButtonItem(barButtonSystemItem: .refresh, target: self, action: #selector(reloadPage))
    let openIn = UIBarButtonItem(title: "Open in…", style: .plain, target: self, action: #selector(showOpenIn(_:)))
    let gap = UIBarButtonItem(barButtonSystemItem: .flexibleSpace, target: nil, action: nil)
    toolbar.items = [back, gap, forward, gap, reload, gap, openIn]
    toolbar.tintColor = UIColor(red: 0.79, green: 0.63, blue: 0.29, alpha: 1)

    webView.navigationDelegate = self
    webView.allowsBackForwardNavigationGestures = true

    for v in [bar, webView, toolbar] as [UIView] {
      v.translatesAutoresizingMaskIntoConstraints = false
      view.addSubview(v)
    }
    let safe = view.safeAreaLayoutGuide
    NSLayoutConstraint.activate([
      bar.topAnchor.constraint(equalTo: safe.topAnchor, constant: 8),
      bar.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 12),
      bar.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -12),
      address.heightAnchor.constraint(equalToConstant: 36),
      webView.topAnchor.constraint(equalTo: bar.bottomAnchor, constant: 8),
      webView.leadingAnchor.constraint(equalTo: view.leadingAnchor),
      webView.trailingAnchor.constraint(equalTo: view.trailingAnchor),
      webView.bottomAnchor.constraint(equalTo: toolbar.topAnchor),
      toolbar.leadingAnchor.constraint(equalTo: view.leadingAnchor),
      toolbar.trailingAnchor.constraint(equalTo: view.trailingAnchor),
      toolbar.bottomAnchor.constraint(equalTo: safe.bottomAnchor),
    ])

    webView.load(URLRequest(url: start))
    updateButtons()
  }

  private func updateButtons() {
    back.isEnabled = webView.canGoBack
    forward.isEnabled = webView.canGoForward
  }

  /// What was typed, as a web address: a scheme is added when missing.
  static func address(from text: String) -> URL? {
    let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !trimmed.isEmpty, !trimmed.contains(" ") else { return nil }
    let withScheme = trimmed.contains("://") ? trimmed : "https://\(trimmed)"
    guard let url = URL(string: withScheme), let scheme = url.scheme?.lowercased(),
      scheme == "http" || scheme == "https", url.host != nil
    else { return nil }
    return url
  }

  func textFieldShouldReturn(_ textField: UITextField) -> Bool {
    if let url = BrowserViewController.address(from: textField.text ?? "") {
      webView.load(URLRequest(url: url))
      textField.resignFirstResponder()
    }
    return true
  }

  func webView(_ webView: WKWebView, didCommit navigation: WKNavigation!) {
    if !address.isFirstResponder { address.text = webView.url?.absoluteString }
    updateButtons()
  }

  func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
    updateButtons()
  }

  @objc private func close() {
    dismiss(animated: true)
  }

  @objc private func goBack() {
    webView.goBack()
  }

  @objc private func goForward() {
    webView.goForward()
  }

  @objc private func reloadPage() {
    webView.reload()
  }

  @objc private func showOpenIn(_ sender: UIBarButtonItem) {
    guard let url = webView.url ?? Optional(start) else { return }
    let sheet = UIAlertController(title: url.host, message: nil, preferredStyle: .actionSheet)
    let browsers = installedBrowsers()
    for browser in browsers {
      sheet.addAction(UIAlertAction(title: browser.name, style: .default) { _ in
        openLink(url, in: browser, privately: false) { _ in }
      })
      if browser.supportsPrivate {
        sheet.addAction(UIAlertAction(title: "\(browser.name) (private)", style: .default) { _ in
          openLink(url, in: browser, privately: true) { _ in }
        })
      }
    }
    if browsers.isEmpty {
      sheet.message = "No other browsers found."
    }
    sheet.addAction(UIAlertAction(title: "Cancel", style: .cancel))
    sheet.popoverPresentationController?.barButtonItem = sender
    present(sheet, animated: true)
  }
}
