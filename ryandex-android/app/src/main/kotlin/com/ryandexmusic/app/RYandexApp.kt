package com.ryandexmusic.app

import android.app.Application
import coil.ImageLoader
import coil.ImageLoaderFactory
import coil.disk.DiskCache
import coil.memory.MemoryCache
import com.ryandexmusic.app.data.ConfigStore
import com.ryandexmusic.app.data.TrackCache

class RYandexApp : Application(), ImageLoaderFactory {
    lateinit var configStore: ConfigStore
        private set
    lateinit var trackCache: TrackCache
        private set

    override fun onCreate() {
        super.onCreate()
        configStore = ConfigStore(this)
        trackCache = TrackCache(this)
    }

    override fun newImageLoader(): ImageLoader {
        return ImageLoader.Builder(this)
            .memoryCache {
                MemoryCache.Builder(this)
                    .maxSizePercent(0.20)
                    .build()
            }
            .diskCache {
                DiskCache.Builder()
                    .directory(cacheDir.resolve("cover_cache"))
                    .maxSizeBytes(64L * 1024L * 1024L)
                    .build()
            }
            .crossfade(true)
            .build()
    }
}
