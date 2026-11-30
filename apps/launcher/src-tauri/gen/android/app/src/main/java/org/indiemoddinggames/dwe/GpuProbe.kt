package org.indiemoddinggames.dwe

import android.opengl.EGL14
import android.opengl.EGLConfig
import android.opengl.GLES20
import android.util.Log

data class GlStrings(val renderer: String = "", val vendor: String = "", val version: String = "")

object GpuProbe {
    private const val GLES_VERSION = 2
    private const val PBUFFER_SIDE = 1

    fun glStrings(): GlStrings {
        val none = GlStrings()
        val display = EGL14.eglGetDisplay(EGL14.EGL_DEFAULT_DISPLAY)
        if (display == EGL14.EGL_NO_DISPLAY) return none
        val versions = IntArray(2)
        if (!EGL14.eglInitialize(display, versions, 0, versions, 1)) return none
        var context = EGL14.EGL_NO_CONTEXT
        var surface = EGL14.EGL_NO_SURFACE
        try {
            val wanted = intArrayOf(
                EGL14.EGL_RENDERABLE_TYPE, EGL14.EGL_OPENGL_ES2_BIT,
                EGL14.EGL_SURFACE_TYPE, EGL14.EGL_PBUFFER_BIT,
                EGL14.EGL_NONE,
            )
            val configs = arrayOfNulls<EGLConfig>(1)
            val count = IntArray(1)
            if (!EGL14.eglChooseConfig(display, wanted, 0, configs, 0, 1, count, 0) || count[0] < 1) return none
            val contextAttributes = intArrayOf(EGL14.EGL_CONTEXT_CLIENT_VERSION, GLES_VERSION, EGL14.EGL_NONE)
            val surfaceAttributes = intArrayOf(EGL14.EGL_WIDTH, PBUFFER_SIDE, EGL14.EGL_HEIGHT, PBUFFER_SIDE, EGL14.EGL_NONE)
            context = EGL14.eglCreateContext(display, configs[0], EGL14.EGL_NO_CONTEXT, contextAttributes, 0)
            surface = EGL14.eglCreatePbufferSurface(display, configs[0], surfaceAttributes, 0)
            if (context == EGL14.EGL_NO_CONTEXT || surface == EGL14.EGL_NO_SURFACE) return none
            if (!EGL14.eglMakeCurrent(display, surface, surface, context)) return none
            return GlStrings(
                GLES20.glGetString(GLES20.GL_RENDERER) ?: "",
                GLES20.glGetString(GLES20.GL_VENDOR) ?: "",
                GLES20.glGetString(GLES20.GL_VERSION) ?: "",
            )
        } catch (error: Exception) {
            Log.w(Contract.LOG_TAG, "the GPU could not be read: ${error.message}")
            return none
        } finally {
            EGL14.eglMakeCurrent(display, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_CONTEXT)
            if (surface != EGL14.EGL_NO_SURFACE) EGL14.eglDestroySurface(display, surface)
            if (context != EGL14.EGL_NO_CONTEXT) EGL14.eglDestroyContext(display, context)
            // The display is not terminated: it is the process's own, shared with the WebView.
        }
    }
}
