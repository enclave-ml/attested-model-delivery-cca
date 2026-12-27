// The library's entry point: a model that runs inside a CCA realm on this device.
package io.github.enclaveml.realm

import android.content.Context
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.trySendBlocking
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.channelFlow
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

/**
 * A model that runs inside a CCA realm. The realm attests itself to the delivery server, which
 * releases the model's key only to an approved realm. The app downloads and relays the encrypted
 * model but never sees the key or the decrypted weights.
 *
 * Operations run one at a time; a call waits for the one before it to finish.
 */
class PrivateModel(context: Context, private val config: PrivateModelConfig) : AutoCloseable {
    sealed interface Status {
        data object Stopped : Status
        data object Starting : Status
        data class Downloading(val bytes: Long, val total: Long) : Status
        data object Attesting : Status
        data class Delivering(val segment: Long, val total: Long) : Status
        data class Ready(val modelId: String, val version: Long) : Status
        data class Failed(val message: String) : Status
    }

    companion object {
        /**
         * Why a PrivateModel cannot run on this device, or null if it can: no helper running, or
         * the helper finds no KVM or no realm image.
         */
        suspend fun unavailableReason(config: PrivateModelConfig): String? =
            withContext(Dispatchers.IO) { RealmHost.unavailableReason(config) }
    }

    private val appContext = context.applicationContext
    private val mutex = Mutex()
    private val host = RealmHost(config) { reason ->
        loaded = null
        _status.value = Status.Failed(reason)
    }
    private val server = DeliveryServer(appContext, config)
    private val download = ModelDownload(File(appContext.filesDir, "private-model"))
    private val _status = MutableStateFlow<Status>(Status.Stopped)

    @Volatile
    private var loaded: Manifest? = null

    val status: StateFlow<Status> = _status.asStateFlow()

    /**
     * Makes sure a model is loaded. A new realm has none, so it attests itself and the model is
     * delivered, which needs the server every time. The encrypted model is downloaded only once.
     * [update] gets a newer version.
     */
    suspend fun ensureLoaded() = operation {
        startRealm()
        if (loaded == null) deliver(server.manifest())
        ready()
    }

    /** Asks the server for its current model and delivers it if it differs from the loaded one. */
    suspend fun update() = operation {
        startRealm()
        val manifest = server.manifest()
        val current = loaded
        if (current == null || current.modelId != manifest.modelId || current.version != manifest.version) {
            deliver(manifest)
        }
        ready()
    }

    /**
     * Completes [prompt] and emits the text as it is generated. The prompt is passed to the model as
     * is, so apply the model's chat template first. Without [sampling], the model always takes the
     * likeliest token, so the same prompt gets the same answer.
     */
    fun generate(prompt: String, maxTokens: Int = 128, sampling: Sampling? = null): Flow<String> = channelFlow {
        require(prompt.isNotEmpty()) { "The prompt is empty" }
        mutex.withLock {
            withContext(Dispatchers.IO) {
                check(loaded != null) { "No model is loaded; call ensureLoaded() first" }
                val text = Utf8Pieces()
                payload { client ->
                    client.prompt(prompt, maxTokens, sampling) { piece ->
                        text.decode(piece).takeIf { it.isNotEmpty() }?.let { trySendBlocking(it).getOrThrow() }
                    }
                }
                text.finish().takeIf { it.isNotEmpty() }?.let { send(it) }
            }
        }
    }

    /** Stops the realm. Its memory, with the model, is gone; [ensureLoaded] delivers it again. */
    suspend fun stop() = operation {
        host.stop()
        loaded = null
        _status.value = Status.Stopped
    }

    /** Stops the realm and deletes the downloaded encrypted model. */
    suspend fun reset() = operation {
        host.stop()
        download.delete()
        loaded = null
        _status.value = Status.Stopped
        config.log("Stopped the realm and deleted the downloaded model")
    }

    /** Stops the realm without waiting. */
    override fun close() {
        host.stopLater()
        loaded = null
        _status.value = Status.Stopped
    }

    /** Runs [block] on a background thread, one operation at a time, reporting failures in [status]. */
    private suspend fun <T> operation(block: () -> T): T = mutex.withLock {
        withContext(Dispatchers.IO) {
            try {
                block()
            } catch (e: Exception) {
                _status.value = Status.Failed(e.message ?: e.javaClass.simpleName)
                throw e
            }
        }
    }

    private fun startRealm() {
        if (host.isRunning) return
        loaded = null
        _status.value = Status.Starting
        host.start()
    }

    private fun ready() {
        val model = checkNotNull(loaded)
        _status.value = Status.Ready(model.modelId, model.version)
    }

    private fun <T> payload(block: (PayloadClient) -> T): T =
        PayloadClient.use(config.helperPort, block)

    /** Attests the realm and streams [manifest]'s model into it. */
    private fun deliver(manifest: Manifest) {
        _status.value = Status.Attesting
        val session = server.openSession(manifest)
        val evidence = payload { it.attest(session.nonce) }
        val release = server.attest(session, evidence)
        config.log("The server accepted the realm's attestation and released the key")

        payload { it.provision(manifest, release) }
        download.download(server, manifest) { bytes, size -> _status.value = Status.Downloading(bytes, size) }
        val total = manifest.segmentCount
        payload { client ->
            download.segments(manifest).use { segments ->
                for (index in 0 until total) {
                    _status.value = Status.Delivering(index, total)
                    client.segment(index, index == total - 1, segments.read(index))
                }
            }
        }
        config.log("The realm decrypted, verified and loaded the model")
        loaded = manifest
    }
}

/**
 * How the model picks each token: at random among the likeliest ones, narrowed to the [topK]
 * likeliest and to those making up [topP] of the probability. Use your model's recommended values.
 */
data class Sampling(val temperature: Float, val topK: Int? = null, val topP: Float? = null)