# Keep line numbers and file names for readable stack traces
-keepattributes SourceFile,LineNumberTable
-renamesourcefileattribute SourceFile

# kotlinx.serialization
-keepattributes *Annotation*, InnerClasses
-dontnote kotlinx.serialization.AnnotationsKt
-keepclassmembers class kotlinx.serialization.json.** {
    *** Companion;
}
-keepclasseswithmembers class kotlinx.serialization.json.** {
    kotlinx.serialization.KSerializer serializer(...);
}
-keep,includedescriptorclasses class com.ryandexmusic.app.**$$serializer { *; }
-keepclassmembers class com.ryandexmusic.app.** {
    *** Companion;
}
-keepclasseswithmembers class com.ryandexmusic.app.** {
    kotlinx.serialization.KSerializer serializer(...);
}

# App data models & navigation keys
-keep class com.ryandexmusic.app.data.** { *; }
-keep class com.ryandexmusic.app.NavigationKeys** { *; }

# OkHttp / Okio optional deps
-dontwarn okhttp3.**
-dontwarn okio.**
-dontwarn javax.annotation.**
-dontwarn org.conscrypt.**
-dontwarn org.bouncycastle.**
-dontwarn org.openjsse.**

# Media3 / ExoPlayer
-keep class androidx.media3.** { *; }
-dontwarn androidx.media3.**
