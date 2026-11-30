package org.indiemoddinggames.dwe

import android.app.Activity
import android.content.ClipData
import android.content.Intent
import androidx.core.content.FileProvider
import java.io.File

object ShareSheet {
    fun shareable(activity: Activity, path: String): File? {
        val allowed = File(activity.cacheDir, Contract.SHARE_FOLDER).canonicalFile
        val file = File(path).canonicalFile
        return if (file.parentFile == allowed && file.isFile) file else null
    }

    fun open(activity: Activity, file: File, mime: String, title: String?) {
        val uri = FileProvider.getUriForFile(activity, activity.packageName + Contract.FILE_PROVIDER_SUFFIX, file)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = mime
            putExtra(Intent.EXTRA_STREAM, uri)
            putExtra(Intent.EXTRA_SUBJECT, file.nameWithoutExtension)
            clipData = ClipData.newRawUri(file.name, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        activity.startActivity(Intent.createChooser(send, title))
    }
}
