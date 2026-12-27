// The message format of the payload and the helper: a length, then one CBOR map.
package io.github.enclaveml.realm

import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.dataformat.cbor.databind.CBORMapper
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.EOFException
import java.io.IOException
import java.net.Socket

/** The payload or the helper answered a request with an error. */
class PayloadException(message: String) : IOException(message)

/** Requests and replies over [socket], one request at a time. */
internal class MessageConnection(private val socket: Socket) : AutoCloseable {
    private val input = DataInputStream(socket.getInputStream().buffered())
    private val output = DataOutputStream(socket.getOutputStream().buffered())

    /** Sends [message] and reads replies: `data` goes to [onData], `ok` is returned, `error` thrown. */
    fun request(message: Map<String, Any>, onData: (ByteArray) -> Unit = {}): JsonNode {
        val body = cbor.writeValueAsBytes(message)
        output.writeInt(body.size)
        output.write(body)
        output.flush()
        while (true) {
            val length = try {
                input.readInt()
            } catch (e: EOFException) {
                throw IOException("The other side closed the connection", e)
            }
            if (length !in 0..MAX_MESSAGE_BYTES) throw IOException("Received a message of $length bytes")
            val reply = cbor.readTree(ByteArray(length).also { input.readFully(it) })
            when (reply.path("type").asText()) {
                "data" -> onData(reply.path("text").binaryValue())
                "ok" -> return reply
                "error" -> throw PayloadException(reply.path("message").asText())
                else -> throw IOException("Received an unknown reply")
            }
        }
    }

    override fun close() {
        runCatching { socket.close() }
    }

    private companion object {
        const val MAX_MESSAGE_BYTES = 2 * 1024 * 1024
        val cbor = CBORMapper()
    }
}