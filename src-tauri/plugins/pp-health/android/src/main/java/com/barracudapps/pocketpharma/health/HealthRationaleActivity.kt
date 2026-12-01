package com.barracudapps.pocketpharma.health

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import java.util.Locale

/**
 * Target of Health Connect's "privacy policy" link
 * (`androidx.health.ACTION_SHOW_PERMISSIONS_RATIONALE` before Android 14,
 * `VIEW_PERMISSION_USAGE` with the HEALTH_PERMISSIONS category from Android 14).
 * It opens PocketPharma's privacy policy, in the phone's language, in the
 * browser and closes at once. This is the only place the plugin starts a
 * browser, and only because Health Connect asked the user to read the policy.
 */
class HealthRationaleActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val lang = Locale.getDefault().language.lowercase(Locale.ROOT)
        val doc = if (lang in setOf("fr", "nl", "de", "it", "pt", "es")) lang else "en"
        val url = "https://barracudapps.github.io/PocketPharma/legal/privacy-policy.$doc.html"
        try {
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (e: ActivityNotFoundException) {
            // No browser: nothing to show.
        }
        finish()
    }
}
