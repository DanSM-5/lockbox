package io.github.dansm5.lockbox

import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  /**
   * The app draws edge to edge, but some WebViews (older or vendor builds, as on some Huawei phones)
   * report `env(safe-area-inset-*)` as 0, so the tab bar slid under the system buttons (D-042).
   * Pass the real system bar sizes to the page as CSS variables: the page reads them once at start
   * through `LockboxBars.get()`, and every later change (rotation, folding, switching to buttons)
   * is pushed to it.
   */
  override fun onWebViewCreate(webView: WebView) {
    val bars = SystemBars()
    webView.addJavascriptInterface(bars, "LockboxBars")
    ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
      val i = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      val density = view.resources.displayMetrics.density
      bars.json = barsJson(i.top / density, i.right / density, i.bottom / density, i.left / density)
      webView.evaluateJavascript("window.lockboxSetBars&&window.lockboxSetBars(${bars.json})", null)
      insets
    }
  }

  private class SystemBars {
    @Volatile var json: String = barsJson(0f, 0f, 0f, 0f)

    @JavascriptInterface
    fun get(): String = json
  }
}

/** The bar sizes in CSS pixels, as JSON. */
internal fun barsJson(top: Float, right: Float, bottom: Float, left: Float): String =
  "{\"top\":%.1f,\"right\":%.1f,\"bottom\":%.1f,\"left\":%.1f}".format(java.util.Locale.ROOT, top, right, bottom, left)
