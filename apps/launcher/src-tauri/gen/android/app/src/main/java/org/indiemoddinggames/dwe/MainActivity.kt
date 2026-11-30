package org.indiemoddinggames.dwe

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import android.system.Os
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    Os.setenv("DWE_ANDROID_FILES", filesDir.absolutePath, true)
    Os.setenv("DWE_ANDROID_LIBS", applicationInfo.nativeLibraryDir, true)
    Os.setenv("DWE_ANDROID_GAME", if (gameIntent() != null) "1" else "0", true)
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  private fun gameIntent(): Intent? {
    val intent = Intent(ACTION_PLAY).addCategory(Intent.CATEGORY_DEFAULT).setPackage(packageName)
    return if (packageManager.resolveActivity(intent, 0) != null) intent else null
  }

  fun startGame(args: Array<String>): Boolean {
    val intent = gameIntent() ?: return false
    startActivity(intent.putExtra(EXTRA_ARGS, args))
    return true
  }

  fun documentName(uri: String): String? =
    runCatching {
      contentResolver.query(Uri.parse(uri), arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
        if (it.moveToFirst()) it.getString(0) else null
      }
    }.getOrNull()

  fun openDocument(uri: String): Int =
    runCatching { contentResolver.openFileDescriptor(Uri.parse(uri), "r")?.detachFd() }.getOrNull() ?: -1

  companion object {
    const val ACTION_PLAY = "org.indiemoddinggames.dwe.action.PLAY"
    const val EXTRA_ARGS = "org.indiemoddinggames.dwe.extra.ARGS"
  }
}
