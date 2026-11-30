package org.indiemoddinggames.dwe

import app.tauri.annotation.InvokeArg

const val DEFAULT_SHARE_MIME = "application/octet-stream"

@InvokeArg
class PickedArgs {
    lateinit var uri: String
}

@InvokeArg
class ShareArgs {
    lateinit var path: String
    var mime: String = DEFAULT_SHARE_MIME
    var title: String? = null
}

@InvokeArg
class LaunchArgs {
    var args: Array<String> = emptyArray()
}
