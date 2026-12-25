import AppKit
import WebKit
// film page.html first last width height > raw rgba at twice that size, 60 frames a second
let a = CommandLine.arguments, last = Int(a[3])!, W = Int(a[4])!, H = Int(a[5])!
class D: NSObject, WKNavigationDelegate {
  var i = Int(a[2])!
  let v = WKWebView(frame: NSRect(x: 0, y: 0, width: W, height: H)), win: NSWindow
  override init() { win = NSWindow(contentRect: NSRect(x: -5000, y: -5000, width: W, height: H), styleMask: .borderless, backing: .buffered, defer: false); super.init(); win.contentView = v; v.navigationDelegate = self
    v.loadFileURL(URL(fileURLWithPath: a[1]), allowingReadAccessTo: URL(fileURLWithPath: "/Users/manish-ach/syncbridge")) }
  func webView(_ w: WKWebView, didFinish n: WKNavigation!) { DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { self.frame() } }
  func frame() {
    if i > last { exit(0) }
    v.evaluateJavaScript("render(\(Double(i) / 60)); 1") { _, e in
      if let e { FileHandle.standardError.write("\(e)\n".data(using: .utf8)!); exit(1) }
      let c = WKSnapshotConfiguration(); c.snapshotWidth = NSNumber(value: W)
      self.v.takeSnapshot(with: c) { img, _ in
        let cg = img!.cgImage(forProposedRect: nil, context: nil, hints: nil)!
        var px = Data(count: W * 2 * H * 2 * 4)
        px.withUnsafeMutableBytes { p in let x = CGContext(data: p.baseAddress, width: W * 2, height: H * 2, bitsPerComponent: 8, bytesPerRow: W * 2 * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!; x.interpolationQuality = .high; x.draw(cg, in: CGRect(x: 0, y: 0, width: W * 2, height: H * 2)) }
        FileHandle.standardOutput.write(px); self.i += 1; self.frame()
      } } } }
let app = NSApplication.shared; app.setActivationPolicy(.prohibited); let d = D(); app.run()
