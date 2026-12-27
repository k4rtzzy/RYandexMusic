package com.ryandexmusic.app.data

import android.content.Context
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

class ConfigStore(context: Context) {
    private val prefs = context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
    }

    fun load(): NativeConfig {
        val raw = prefs.getString(KEY_CONFIG, null) ?: return NativeConfig()
        return runCatching {
            val parsed = json.decodeFromString<NativeConfig>(raw)
            if (parsed.eqBands.size != 10) {
                parsed.copy(eqBands = List(10) { parsed.eqBands.getOrElse(it) { 0f } })
            } else {
                parsed
            }
        }.getOrDefault(NativeConfig())
    }

    fun save(config: NativeConfig) {
        runCatching {
            val encoded = json.encodeToString(config)
            prefs.edit().putString(KEY_CONFIG, encoded).apply()
        }
    }

    companion object {
        private const val PREFS_NAME = "ryandex_native_prefs"
        private const val KEY_CONFIG = "config_json"

        fun pushRecent(list: List<HistoryEntry>, entry: HistoryEntry): List<HistoryEntry> {
            val updated = ArrayList<HistoryEntry>(minOf(list.size + 1, 50))
            updated.add(entry)
            for (item in list) {
                if (item.id != entry.id) {
                    updated.add(item)
                }
                if (updated.size >= 50) break
            }
            return updated
        }
    }
}
