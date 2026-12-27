// Requests to the payload inside the realm. The helper relays them from TCP to vsock.
package io.github.enclaveml.realm

/** One connection to the payload. The payload serves one connection at a time. */
internal class PayloadClient private constructor(private val connection: MessageConnection) : AutoCloseable {
    /** The realm's CCA token, and the key it attests. */
    class Evidence(val token: ByteArray, val publicKey: ByteArray)

    /** Succeeds once the payload is serving. */
    fun ready() {
        connection.request(mapOf("type" to "ready"))
    }

    /** Has the payload make a fresh key and attest it together with [nonce]. */
    fun attest(nonce: ByteArray): Evidence {
        val reply = connection.request(mapOf("type" to "attest", "nonce" to nonce))
        return Evidence(reply.path("token").binaryValue(), reply.path("public_key").binaryValue())
    }

    /** Hands over the signed manifest and key release. The payload then waits for the segments. */
    fun provision(manifest: Manifest, release: ByteArray) {
        val next = connection.request(mapOf("type" to "provision", "manifest" to manifest.signed, "release" to release))
            .path("next_index").asLong()
        // The payload can also resume a delivery, but only for a release it has seen; ours is new.
        check(next == 0L) { "The payload asked to start at segment $next" }
    }

    /** Sends encrypted segment [index]; [final] marks the last one. */
    fun segment(index: Long, final: Boolean, ciphertext: ByteArray) {
        val next = connection.request(mapOf("type" to "chunk", "index" to index, "final" to final, "ciphertext" to ciphertext))
            .path("next_index").asLong()
        check(next == index + 1) { "The payload asked for segment $next after segment $index" }
    }

    /** Completes [prompt], passing each piece of generated text to [onText] as it arrives. */
    fun prompt(prompt: String, maxTokens: Int, sampling: Sampling?, onText: (ByteArray) -> Unit) {
        val message = buildMap<String, Any> {
            put("type", "prompt")
            put("prompt", prompt)
            put("max_tokens", maxTokens)
            sampling?.let {
                put("temperature", it.temperature)
                it.topK?.let { k -> put("top_k", k) }
                it.topP?.let { p -> put("top_p", p) }
            }
        }
        connection.request(message, onText)
    }

    override fun close() = connection.close()

    companion object {
        /** Runs [block] on a new connection to the payload, through the helper. */
        fun <T> use(helperPort: Int, block: (PayloadClient) -> T): T =
            HelperClient.connectToPayload(helperPort).use { block(PayloadClient(it)) }
    }
}
