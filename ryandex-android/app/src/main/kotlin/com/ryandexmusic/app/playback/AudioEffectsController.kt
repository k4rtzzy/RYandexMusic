package com.ryandexmusic.app.playback

import android.media.audiofx.Equalizer
import android.media.audiofx.LoudnessEnhancer
import com.ryandexmusic.app.data.EqPresets
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlin.math.abs
import kotlin.math.ln

data class AudioEffectsState(
    val eqEnabled: Boolean = false,
    val eqBandsDb: List<Float> = List(10) { 0f },
    val normalizeEnabled: Boolean = false
)

object AudioEffectsBridge {
    private val _state = MutableStateFlow(AudioEffectsState())
    val state: StateFlow<AudioEffectsState> = _state.asStateFlow()

    fun update(eqEnabled: Boolean, eqBandsDb: List<Float>, normalizeEnabled: Boolean) {
        _state.value = AudioEffectsState(
            eqEnabled = eqEnabled,
            eqBandsDb = if (eqBandsDb.size == 10) eqBandsDb else List(10) { eqBandsDb.getOrElse(it) { 0f } },
            normalizeEnabled = normalizeEnabled
        )
    }
}

class AudioEffectsController {
    private var equalizer: Equalizer? = null
    private var loudnessEnhancer: LoudnessEnhancer? = null
    private var attachedSessionId: Int = 0

    private var currentState: AudioEffectsState = AudioEffectsState()

    fun attachToSession(audioSessionId: Int) {
        if (audioSessionId == 0 || audioSessionId == attachedSessionId) return
        release()
        attachedSessionId = audioSessionId
        runCatching { equalizer = Equalizer(0, audioSessionId) }
        runCatching { loudnessEnhancer = LoudnessEnhancer(audioSessionId) }
        applyState(currentState)
    }

    fun applyState(state: AudioEffectsState) {
        currentState = state
        applyEq()
        applyNormalize()
    }

    private fun applyEq() {
        val eq = equalizer ?: return
        runCatching {
            eq.enabled = currentState.eqEnabled
            if (!currentState.eqEnabled) return@runCatching
            val numBands = eq.numberOfBands.toInt()
            val range = eq.bandLevelRange
            val minMb = range.getOrNull(0)?.toInt() ?: -1500
            val maxMb = range.getOrNull(1)?.toInt() ?: 1500

            for (band in 0 until numBands) {
                val centerHz = (eq.getCenterFreq(band.toShort()) / 1000f).coerceAtLeast(20f)
                val targetDb = interpolateDb(centerHz)
                val targetMb = (targetDb * 100f).toInt().coerceIn(minMb, maxMb)
                eq.setBandLevel(band.toShort(), targetMb.toShort())
            }
        }
    }

    private fun interpolateDb(freqHz: Float): Float {
        val logF = ln(freqHz)
        var bestIdx = 0
        var bestDist = Float.MAX_VALUE
        for (i in EqPresets.FREQS.indices) {
            val d = abs(ln(EqPresets.FREQS[i]) - logF)
            if (d < bestDist) {
                bestDist = d
                bestIdx = i
            }
        }
        return currentState.eqBandsDb.getOrElse(bestIdx) { 0f }
    }

    private fun applyNormalize() {
        val le = loudnessEnhancer ?: return
        runCatching {
            le.enabled = currentState.normalizeEnabled
            le.setTargetGain(if (currentState.normalizeEnabled) 350 else 0)
        }
    }

    fun release() {
        runCatching { equalizer?.release() }
        runCatching { loudnessEnhancer?.release() }
        equalizer = null
        loudnessEnhancer = null
        attachedSessionId = 0
    }
}
