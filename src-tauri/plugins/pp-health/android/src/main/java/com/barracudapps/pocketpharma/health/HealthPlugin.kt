package com.barracudapps.pocketpharma.health

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Build
import androidx.activity.result.ActivityResult
import androidx.health.connect.client.HealthConnectClient
import androidx.health.connect.client.HealthConnectFeatures
import androidx.health.connect.client.PermissionController
import androidx.health.connect.client.feature.ExperimentalPersonalHealthRecordApi
import androidx.health.connect.client.permission.HealthPermission
import androidx.health.connect.client.records.HeightRecord
import androidx.health.connect.client.records.MedicalResource
import androidx.health.connect.client.records.WeightRecord
import androidx.health.connect.client.records.metadata.Metadata
import androidx.health.connect.client.request.ReadMedicalResourcesInitialRequest
import androidx.health.connect.client.request.ReadMedicalResourcesPageRequest
import androidx.health.connect.client.request.ReadMedicalResourcesRequest
import androidx.health.connect.client.request.ReadRecordsRequest
import androidx.health.connect.client.time.TimeRangeFilter
import androidx.health.connect.client.units.Mass
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.time.Instant
import java.time.ZoneId
import java.time.temporal.ChronoUnit
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

private const val HEALTH_CONNECT_PACKAGE = "com.google.android.apps.healthdata"
private const val HEALTH_CONNECT_SETTINGS_ACTION = "androidx.health.ACTION_HEALTH_CONNECT_SETTINGS"

@InvokeArg
class KindsArgs {
    var kinds: Array<String> = arrayOf()
}

@InvokeArg
class ReadArgs {
    var kinds: Array<String> = arrayOf()
    var days: Int = 365
}

@InvokeArg
class WriteWeightArgs {
    var kg: Double = 0.0
    var timeMs: Long = 0
}

/**
 * Local exchange with Health Connect. Nothing here touches the network and
 * nothing runs in the background: every call answers a button the user tapped.
 *
 * The client library needs API 26; the app supports API 24, so every entry
 * point checks the SDK level first and reports "unsupported" below it.
 */
@OptIn(ExperimentalPersonalHealthRecordApi::class)
@TauriPlugin
class HealthPlugin(private val activity: Activity) : Plugin(activity) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    // ------------------------------------------------------------ helpers --

    private fun apiOk() = Build.VERSION.SDK_INT >= 26

    /** available | not_installed | update_required | unsupported */
    private fun sdkState(): String {
        if (!apiOk()) return "unsupported"
        return when (HealthConnectClient.getSdkStatus(activity)) {
            HealthConnectClient.SDK_AVAILABLE -> "available"
            HealthConnectClient.SDK_UNAVAILABLE_PROVIDER_UPDATE_REQUIRED -> "update_required"
            else -> if (isInstallable()) "not_installed" else "unsupported"
        }
    }

    /** Before Android 14 Health Connect is a Play Store app: only then can the user install it. */
    private fun isInstallable() = Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE

    private fun client(): HealthConnectClient = HealthConnectClient.getOrCreate(activity)

    private fun recordsAvailable(c: HealthConnectClient): Boolean =
        try {
            c.features.getFeatureStatus(HealthConnectFeatures.FEATURE_PERSONAL_HEALTH_RECORD) ==
                HealthConnectFeatures.FEATURE_STATUS_AVAILABLE
        } catch (e: Throwable) {
            false
        }

    private fun historyAvailable(c: HealthConnectClient): Boolean =
        try {
            c.features.getFeatureStatus(HealthConnectFeatures.FEATURE_READ_HEALTH_DATA_HISTORY) ==
                HealthConnectFeatures.FEATURE_STATUS_AVAILABLE
        } catch (e: Throwable) {
            false
        }

    private val recordPermissions = listOf(
        HealthPermission.PERMISSION_READ_MEDICAL_DATA_ALLERGIES_INTOLERANCES,
        HealthPermission.PERMISSION_READ_MEDICAL_DATA_CONDITIONS,
        HealthPermission.PERMISSION_READ_MEDICAL_DATA_MEDICATIONS,
        HealthPermission.PERMISSION_READ_MEDICAL_DATA_VACCINES,
    )

    /** Android permissions that make up one permission kind. */
    private fun permissionsFor(kind: String, c: HealthConnectClient): Set<String> = when (kind) {
        "weight_read" -> setOf(HealthPermission.getReadPermission(WeightRecord::class))
        "height_read" -> setOf(HealthPermission.getReadPermission(HeightRecord::class))
        "weight_write" -> setOf(HealthPermission.getWritePermission(WeightRecord::class))
        "records_read" -> if (recordsAvailable(c)) recordPermissions.toSet() else emptySet()
        else -> emptySet()
    }

    private val allKinds = listOf("weight_read", "height_read", "weight_write", "records_read")

    private suspend fun statusJson(): JSObject {
        val o = JSObject()
        o.put("store", "health_connect")
        val state = sdkState()
        o.put("state", state)
        val granted = JSArray()
        var records = false
        if (state == "available") {
            val c = client()
            records = recordsAvailable(c)
            val have = c.permissionController.getGrantedPermissions()
            for (k in allKinds) {
                val need = permissionsFor(k, c)
                if (need.isNotEmpty() && have.containsAll(need)) granted.put(k)
            }
        }
        o.put("records", records)
        o.put("granted", granted)
        return o
    }

    private fun fail(invoke: Invoke, e: Throwable) {
        invoke.reject(e.message ?: e.javaClass.simpleName)
    }

    // ----------------------------------------------------------- commands --

    @Command
    fun status(invoke: Invoke) {
        scope.launch {
            try {
                invoke.resolve(statusJson())
            } catch (e: Throwable) {
                fail(invoke, e)
            }
        }
    }

    @Command
    fun requestHealthPermissions(invoke: Invoke) {
        val args = invoke.parseArgs(KindsArgs::class.java)
        scope.launch {
            try {
                if (sdkState() != "available") {
                    invoke.resolve(statusJson())
                    return@launch
                }
                val c = client()
                val wanted = HashSet<String>()
                for (k in args.kinds) wanted.addAll(permissionsFor(k, c))
                // Reading more than 30 days back needs the history permission.
                if (args.kinds.any { it == "weight_read" || it == "height_read" } && historyAvailable(c)) {
                    wanted.add(HealthPermission.PERMISSION_READ_HEALTH_DATA_HISTORY)
                }
                val missing = wanted - c.permissionController.getGrantedPermissions()
                if (missing.isEmpty()) {
                    invoke.resolve(statusJson())
                    return@launch
                }
                val intent = PermissionController.createRequestPermissionResultContract()
                    .createIntent(activity, wanted)
                activity.runOnUiThread {
                    try {
                        startActivityForResult(invoke, intent, "permissionsResult")
                    } catch (e: Throwable) {
                        fail(invoke, e)
                    }
                }
            } catch (e: Throwable) {
                fail(invoke, e)
            }
        }
    }

    @ActivityCallback
    fun permissionsResult(invoke: Invoke, @Suppress("UNUSED_PARAMETER") result: ActivityResult) {
        // The answer is read back from Health Connect itself (the source of truth).
        scope.launch {
            try {
                invoke.resolve(statusJson())
            } catch (e: Throwable) {
                fail(invoke, e)
            }
        }
    }

    @Command
    fun read(invoke: Invoke) {
        val args = invoke.parseArgs(ReadArgs::class.java)
        scope.launch {
            try {
                if (sdkState() != "available") {
                    invoke.reject("unavailable")
                    return@launch
                }
                val c = client()
                val have = c.permissionController.getGrantedPermissions()
                val out = JSObject()
                val weights = JSArray()
                val heights = JSArray()
                val records = JSArray()
                val days = args.days.coerceIn(1, 3650).toLong()
                val now = Instant.now()
                if ("weight_read" in args.kinds &&
                    have.contains(HealthPermission.getReadPermission(WeightRecord::class))
                ) {
                    for (r in readAll(c, WeightRecord::class, now, days)) {
                        weights.put(sample(r.time, r.weight.inKilograms))
                    }
                }
                if ("height_read" in args.kinds &&
                    have.contains(HealthPermission.getReadPermission(HeightRecord::class))
                ) {
                    for (r in readAll(c, HeightRecord::class, now, days)) {
                        heights.put(sample(r.time, r.height.inMeters * 100.0))
                    }
                }
                if ("records_read" in args.kinds && recordsAvailable(c)) {
                    readMedical(c, have, records)
                }
                out.put("weights", weights)
                out.put("heights", heights)
                out.put("records", records)
                invoke.resolve(out)
            } catch (e: Throwable) {
                fail(invoke, e)
            }
        }
    }

    private fun sample(t: Instant, v: Double): JSObject {
        val o = JSObject()
        o.put("ms", t.toEpochMilli())
        o.put("value", v)
        return o
    }

    /** Newest first, at most 5 000 records. */
    private suspend fun <T : androidx.health.connect.client.records.Record> readAll(
        c: HealthConnectClient,
        type: kotlin.reflect.KClass<T>,
        now: Instant,
        days: Long,
    ): List<T> {
        val limits = if (days > 30) listOf(days, 30L) else listOf(days)
        for (d in limits) {
            try {
                val out = ArrayList<T>()
                var token: String? = null
                var pages = 0
                do {
                    val resp = c.readRecords(
                        ReadRecordsRequest(
                            recordType = type,
                            timeRangeFilter = TimeRangeFilter.between(now.minus(d, ChronoUnit.DAYS), now.plusSeconds(60)),
                            ascendingOrder = false,
                            pageSize = 1000,
                            pageToken = token,
                        ),
                    )
                    out.addAll(resp.records)
                    token = resp.pageToken
                    pages++
                } while (token != null && pages < 5)
                return out
            } catch (e: SecurityException) {
                // History permission not granted: retry with the default 30-day window.
                if (d == limits.last()) throw e
            }
        }
        return emptyList()
    }

    private suspend fun readMedical(c: HealthConnectClient, have: Set<String>, out: JSArray) {
        val types = listOf(
            MedicalResource.MEDICAL_RESOURCE_TYPE_ALLERGIES_INTOLERANCES to HealthPermission.PERMISSION_READ_MEDICAL_DATA_ALLERGIES_INTOLERANCES,
            MedicalResource.MEDICAL_RESOURCE_TYPE_CONDITIONS to HealthPermission.PERMISSION_READ_MEDICAL_DATA_CONDITIONS,
            MedicalResource.MEDICAL_RESOURCE_TYPE_MEDICATIONS to HealthPermission.PERMISSION_READ_MEDICAL_DATA_MEDICATIONS,
            MedicalResource.MEDICAL_RESOURCE_TYPE_VACCINES to HealthPermission.PERMISSION_READ_MEDICAL_DATA_VACCINES,
        )
        for ((type, permission) in types) {
            if (!have.contains(permission)) continue
            var request: ReadMedicalResourcesRequest = ReadMedicalResourcesInitialRequest(type, emptySet(), 1000)
            var pages = 0
            while (pages < 10) {
                val resp = c.readMedicalResources(request)
                for (r in resp.medicalResources) out.put(r.fhirResource.data)
                val next = resp.nextPageToken ?: break
                request = ReadMedicalResourcesPageRequest(next, 1000)
                pages++
            }
        }
    }

    @Command
    fun writeWeight(invoke: Invoke) {
        val args = invoke.parseArgs(WriteWeightArgs::class.java)
        scope.launch {
            try {
                if (sdkState() != "available") {
                    invoke.reject("unavailable")
                    return@launch
                }
                if (!(args.kg > 0.0 && args.kg < 700.0)) {
                    invoke.reject("invalid weight")
                    return@launch
                }
                val c = client()
                if (!c.permissionController.getGrantedPermissions()
                        .contains(HealthPermission.getWritePermission(WeightRecord::class))
                ) {
                    invoke.reject("permission denied")
                    return@launch
                }
                val at = if (args.timeMs > 0) Instant.ofEpochMilli(args.timeMs) else Instant.now()
                val record = WeightRecord(
                    time = at,
                    zoneOffset = ZoneId.systemDefault().rules.getOffset(at),
                    weight = Mass.kilograms(args.kg),
                    metadata = Metadata.manualEntry(),
                )
                c.insertRecords(listOf(record))
                val o = JSObject()
                o.put("ok", true)
                invoke.resolve(o)
            } catch (e: Throwable) {
                fail(invoke, e)
            }
        }
    }

    @Command
    fun openSettings(invoke: Invoke) {
        try {
            val intent = if (apiOk() && sdkState() == "available") {
                HealthConnectClient.getHealthConnectManageDataIntent(activity)
            } else {
                Intent(HEALTH_CONNECT_SETTINGS_ACTION)
            }
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            activity.startActivity(intent)
            invoke.resolve()
        } catch (e: Throwable) {
            fail(invoke, e)
        }
    }

    @Command
    fun openStore(invoke: Invoke) {
        val pkg = HEALTH_CONNECT_PACKAGE
        try {
            try {
                activity.startActivity(
                    Intent(Intent.ACTION_VIEW, Uri.parse("market://details?id=$pkg&url=healthconnect%3A%2F%2Fonboarding"))
                        .setPackage("com.android.vending")
                        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                )
            } catch (e: ActivityNotFoundException) {
                activity.startActivity(
                    Intent(Intent.ACTION_VIEW, Uri.parse("https://play.google.com/store/apps/details?id=$pkg"))
                        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                )
            }
            invoke.resolve()
        } catch (e: Throwable) {
            fail(invoke, e)
        }
    }
}
