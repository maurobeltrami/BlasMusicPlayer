package org.blasopen.musicplayer

import android.app.UiModeManager
import android.content.Context
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.os.Build
import android.os.SystemClock
import android.view.KeyEvent
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback

// TvInputHelper.kt - Rilevamento Android TV, gestione telecomando Wi-Fi/D-pad, tasti media e Back gerarchico
class TvInputHelper(private val activity: ComponentActivity) {
  val isTv: Boolean = detectTvMode(activity)
  @Volatile var textInputFocused: Boolean = false
  private var lastDpadMs: Long = 0L

  companion object {
    private const val DPAD_DEBOUNCE_MS = 85L

    /** Rileva Android TV tramite UiModeManager, Leanback o assenza di touchscreen */
    fun detectTvMode(ctx: Context): Boolean {
      val ui = ctx.getSystemService(Context.UI_MODE_SERVICE) as? UiModeManager
      val tvUi = ui?.currentModeType == Configuration.UI_MODE_TYPE_TELEVISION
      val pm = ctx.packageManager
      val leanback = pm.hasSystemFeature(PackageManager.FEATURE_LEANBACK)
      val noTouch = !pm.hasSystemFeature(PackageManager.FEATURE_TOUCHSCREEN)
      return tvUi || leanback || noTouch
    }
  }

  /** Applica orientamento landscape e fullscreen immersivo su Android TV (sicuro su Android 11+) */
  fun applyTvWindowMode() {
    if (!isTv) return
    activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
    activity.window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    // Su Android 11 (API 30) PhoneWindow.insetsController richiede che DecorView sia già inizializzata e attaccata
    val decor = activity.window.decorView
    decor.post {
      try {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
          decor.windowInsetsController?.let {
            it.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
            it.systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
          }
        } else {
          @Suppress("DEPRECATION")
          decor.systemUiVisibility = (
            View.SYSTEM_UI_FLAG_FULLSCREEN or
            View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
          )
        }
      } catch (_: Throwable) {}
    }
  }

  /** Intercetta il tasto Back hardware in modalità TV per la risalita gerarchica in JS */
  fun registerBackHandler(webViewProvider: () -> WebView?) {
    if (!isTv) return
    activity.onBackPressedDispatcher.addCallback(activity, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        val wv = webViewProvider() ?: return
        wv.post {
          wv.evaluateJavascript("window.dispatchEvent(new CustomEvent('tv-back-pressed'));", null)
        }
      }
    })
  }

  /** Gestisce i tasti multimediali del telecomando e la navigazione D-pad/OK/Menu */
  fun handleKeyEvent(
    event: KeyEvent,
    dispatchMedia: (String, String?) -> Unit,
    dispatchTvKey: (String) -> Unit
  ): Boolean {
    val code = event.keyCode
    val isDown = event.action == KeyEvent.ACTION_DOWN

    // 1. Tasti multimediali hardware e app telecomando Wi-Fi (funzionano sempre)
    val mediaAction = when (code) {
      KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE -> "toggle"
      KeyEvent.KEYCODE_MEDIA_PLAY -> "play"
      KeyEvent.KEYCODE_MEDIA_PAUSE -> "pause"
      KeyEvent.KEYCODE_MEDIA_STOP -> "stop"
      KeyEvent.KEYCODE_MEDIA_NEXT, KeyEvent.KEYCODE_CHANNEL_UP -> "next"
      KeyEvent.KEYCODE_MEDIA_PREVIOUS, KeyEvent.KEYCODE_CHANNEL_DOWN -> "prev"
      KeyEvent.KEYCODE_MEDIA_FAST_FORWARD -> "ff"
      KeyEvent.KEYCODE_MEDIA_REWIND -> "rw"
      else -> null
    }
    if (mediaAction != null) {
      if (isDown && event.repeatCount == 0) dispatchMedia(mediaAction, null)
      return true
    }

    // 2. Navigazione D-pad/OK/Menu in modalità TV (lasciata libera se si scrive in un input testo)
    if (!isTv || textInputFocused) return false

    val dpadKey = when (code) {
      KeyEvent.KEYCODE_DPAD_UP -> "ArrowUp"
      KeyEvent.KEYCODE_DPAD_DOWN -> "ArrowDown"
      KeyEvent.KEYCODE_DPAD_LEFT -> "ArrowLeft"
      KeyEvent.KEYCODE_DPAD_RIGHT -> "ArrowRight"
      else -> null
    }
    if (dpadKey != null) {
      if (isDown) {
        val now = SystemClock.elapsedRealtime()
        if (now - lastDpadMs >= DPAD_DEBOUNCE_MS) {
          lastDpadMs = now
          dispatchTvKey(dpadKey)
        }
      }
      return true
    }

    val actionKey = when (code) {
      KeyEvent.KEYCODE_DPAD_CENTER, KeyEvent.KEYCODE_ENTER,
      KeyEvent.KEYCODE_NUMPAD_ENTER, KeyEvent.KEYCODE_BUTTON_A -> "Enter"
      KeyEvent.KEYCODE_MENU, KeyEvent.KEYCODE_INFO -> "ContextMenu"
      else -> null
    }
    if (actionKey != null) {
      if (isDown && event.repeatCount == 0) dispatchTvKey(actionKey)
      return true
    }

    return false
  }
}
