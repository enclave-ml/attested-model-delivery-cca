// Tests for the requests to the helper, against a fake one on loopback TCP.
package io.github.enclaveml.realm

import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.dataformat.cbor.databind.CBORMapper
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.IOException
import java.net.InetAddress
import java.net.ServerSocket
import java.util.concurrent.LinkedBlockingQueue
import kotlin.concurrent.thread
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class HelperClientTest {
    private val requests = LinkedBlockingQueue<JsonNode>()

    /** Runs [block] with the port of a helper that gives [reply] to one request. */
    private fun withHelper(reply: Map<String, Any?>, block: (port: Int) -> Unit) {
        ServerSocket(0, 1, InetAddress.getByName("127.0.0.1")).use { server ->
            thread(isDaemon = true) {
                server.accept().use { socket ->
                    val cbor = CBORMapper()
                    val input = DataInputStream(socket.getInputStream())
                    requests.put(cbor.readTree(ByteArray(input.readInt()).also(input::readFully)))
                    val body = cbor.writeValueAsBytes(reply)
                    DataOutputStream(socket.getOutputStream()).run {
                        writeInt(body.size)
                        write(body)
                    }
                }
            }
            block(server.localPort)
        }
    }

    @Test
    fun readsTheStatus() {
        withHelper(mapOf("type" to "ok", "running" to false, "unavailable" to "No Image")) { port ->
            assertEquals(HelperClient.Status(false, "No Image"), HelperClient.use(port) { it.status() })
        }
        withHelper(mapOf("type" to "ok", "running" to true, "unavailable" to null)) { port ->
            assertEquals(HelperClient.Status(true, null), HelperClient.use(port) { it.status() })
        }
    }

    @Test
    fun startsWithMemoryInMebibytes() {
        withHelper(mapOf("type" to "ok")) { port ->
            HelperClient.use(port) { it.start(3L * 1024 * 1024 * 1024, 4) }
        }
        val request = requests.take()
        assertEquals("start", request["type"].asText())
        assertEquals(3072, request["memory_mib"].asInt())
        assertEquals(4, request["cpus"].asInt())
    }

    @Test
    fun throwsTheHelpersErrors() {
        withHelper(mapOf("type" to "error", "message" to "The realm is already running")) { port ->
            val error = assertThrows(PayloadException::class.java) { HelperClient.use(port) { it.start(1, 1) } }
            assertEquals("The realm is already running", error.message)
        }
    }

    @Test
    fun saysThatNoHelperRuns() {
        val port = ServerSocket(0).use { it.localPort }
        val error = assertThrows(IOException::class.java) { HelperClient.use(port) { it.status() } }
        assertTrue(error.message!!.contains("start-helper.sh"))
    }
}