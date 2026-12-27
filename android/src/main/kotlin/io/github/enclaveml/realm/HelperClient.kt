// Requests to the root helper that runs the realm. Message format: docs/helper-messages.md.
package io.github.enclaveml.realm

import java.io.IOException
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket

/** One connection to the helper on this phone. */
internal class HelperClient private constructor(private val connection: MessageConnection) : AutoCloseable {
    /** Whether a realm runs, and why none can run on this phone, if so. */
    data class Status(val running: Boolean, val unavailable: String?)

    fun status(): Status {
        val reply = connection.request(mapOf("type" to "status"))
        return Status(reply.path("running").asBoolean(), reply.path("unavailable").textValue())
    }

    /** Starts the realm. Its payload answers some seconds later. */
    fun start(memoryBytes: Long, cpus: Int) {
        connection.request(mapOf("type" to "start", "memory_mib" to memoryBytes / (1024 * 1024), "cpus" to cpus))
    }

    /** Stops the realm and waits until it is gone. */
    fun stop() {
        connection.request(mapOf("type" to "stop"))
    }

    override fun close() = connection.close()

    companion object {
        private const val TIMEOUT_MS = 2_000

        /** Runs [block] on a new connection to the helper. */
        fun <T> use(port: Int, block: (HelperClient) -> T): T = HelperClient(open(port)).use(block)

        /** A connection that reaches the payload through the helper. */
        fun connectToPayload(port: Int): MessageConnection {
            val connection = open(port)
            try {
                connection.request(mapOf("type" to "connect"))
            } catch (e: IOException) {
                connection.close()
                throw e
            }
            return connection
        }

        private fun open(port: Int): MessageConnection {
            val socket = Socket()
            try {
                socket.tcpNoDelay = true
                socket.connect(InetSocketAddress(InetAddress.getByName("127.0.0.1"), port), TIMEOUT_MS)
            } catch (e: IOException) {
                socket.close()
                throw IOException("The realm helper is not running (port $port); start it with tools/start-helper.sh", e)
            }
            return MessageConnection(socket)
        }
    }
}
