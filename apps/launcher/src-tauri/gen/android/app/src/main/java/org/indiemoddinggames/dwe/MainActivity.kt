package org.indiemoddinggames.dwe

import android.content.res.Configuration
import android.os.Bundle
import android.system.Os
import android.view.View
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import java.io.File
import kotlin.math.roundToInt

class MainActivity : TauriActivity() {
  private var page: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    Os.setenv(Contract.FILES_ENV, filesDir.absolutePath, true)
    Os.setenv(Contract.CACHE_ENV, cacheDir.absolutePath, true)
    Os.setenv(Contract.LIBS_ENV, applicationInfo.nativeLibraryDir, true)
    Os.setenv(Contract.GAME_ENV, if (gameDeclared() && gameLibraryPresent()) Contract.GAME_AVAILABLE else Contract.GAME_UNAVAILABLE, true)
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    val content = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      // The keyboard too: an edge to edge window is not resized for it, and it would cover the field being typed in.
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    page = webView
  }

  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    // A WebView reads the phone's text size only when it is made.
    page?.settings?.textZoom = (newConfig.fontScale * 100).roundToInt()
  }

  private fun gameDeclared(): Boolean = packageManager.resolveActivity(playIntent(this), 0) != null

  private fun gameLibraryPresent(): Boolean = File(applicationInfo.nativeLibraryDir, Contract.GAME_LIBRARY).isFile
}
