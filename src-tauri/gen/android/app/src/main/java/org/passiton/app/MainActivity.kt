package org.passiton.app

import android.content.Context
import android.os.Bundle
import android.print.PrintAttributes
import android.print.PrintManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.WindowCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  // Web pages can't print on Android by themselves, so give ours a way to ask.
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webView.addJavascriptInterface(Printer(webView), "AndroidPrinter")
    webView.addJavascriptInterface(Phone(), "AndroidPhone")
  }

  // The clock and battery sit on the page's colour, which changes with whoever holds the object.
  private inner class Phone {
    @JavascriptInterface
    fun darkStatusIcons(dark: Boolean) = runOnUiThread {
      WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightStatusBars = dark
    }
  }

  private inner class Printer(private val webView: WebView) {
    @JavascriptInterface
    fun print(name: String) = runOnUiThread {
      val printing = getSystemService(Context.PRINT_SERVICE) as PrintManager
      val page = webView.createPrintDocumentAdapter(name)
      printing.print(name, page, PrintAttributes.Builder().build())
    }
  }
}
