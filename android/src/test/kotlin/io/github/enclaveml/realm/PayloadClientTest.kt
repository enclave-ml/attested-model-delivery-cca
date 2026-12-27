// Tests for the requests to the payload, against a fake helper and payload on loopback TCP.
package io.github.enclaveml.realm

import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.dataformat.cbor.databind.CBORMapper
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.EOFException
import java.net.InetAddress
import java.net.ServerSocket
import java.util.concurrent.LinkedBlockingQueue
import kotlin.concurrent.thread
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class PayloadClientTest {
    private val requests = LinkedBlockingQueue<JsonNode>()

    /** Runs [block] with the port of a helper whose payload answers every request with [replies]. */
    private fun withPayload(vararg replies: Map<String, Any?>, block: (port: Int) -> Unit) {
        val cbor = CBORMapper()
        ServerSocket(0, 1, InetAddress.getByName("127.0.0.1")).use { server ->
            thread(isDaemon = true) {
                server.accept().use { socket ->
                    val input = DataInputStream(socket.getInputStream())
                    val output = DataOutputStream(socket.getOutputStream())
                    try {
                        while (true) {
                            val request = cbor.readTree(ByteArray(input.readInt()).also(input::readFully))
                            requests.put(request)
                            val isConnect = request["type"].asText() == "connect"
                            for (reply in if (isConnect) arrayOf(mapOf("type" to "ok")) else replies) {
                                val body = cbor.writeValueAsBytes(reply)
                                output.writeInt(body.size)
                                output.write(body)
                            }
                        }
                    } catch (_: EOFException) {
                        // The client closed the connection.
                    }
                }
            }
            block(server.localPort)
        }
    }

    @Test
    fun connectsThroughTheHelperAndAttests() {
        val evidence = mapOf("type" to "ok", "token" to byteArrayOf(1), "public_key" to byteArrayOf(4))
        withPayload(evidence) { port ->
            val result = PayloadClient.use(port) { it.attest(byteArrayOf(9)) }
            assertArrayEquals(byteArrayOf(1), result.token)
            assertArrayEquals(byteArrayOf(4), result.publicKey)
        }
        assertEquals("connect", requests.take()["type"].asText())
        assertArrayEquals(byteArrayOf(9), requests.take()["nonce"].binaryValue())
    }

    @Test
    fun checksTheNextSegment() {
        withPayload(mapOf("type" to "ok", "next_index" to 3)) { port ->
            PayloadClient.use(port) { client ->
                client.segment(2, false, ByteArray(8))
                assertThrows(IllegalStateException::class.java) { client.segment(3, true, ByteArray(8)) }
            }
        }
    }

    @Test
    fun passesTheTextAsItArrives() {
        val pieces = mutableListOf<String>()
        withPayload(
            mapOf("type" to "data", "text" to "Hel".toByteArray()),
            mapOf("type" to "data", "text" to "lo".toByteArray()),
            mapOf("type" to "ok"),
        ) { port ->
            PayloadClient.use(port) { client ->
                client.prompt("Hi", 16, Sampling(temperature = 0.7f, topK = 20)) { pieces += String(it) }
            }
        }
        assertEquals(listOf("Hel", "lo"), pieces)
        requests.take()
        val request = requests.take()
        assertEquals(20, request["top_k"].asInt())
        assertEquals(false, request.has("top_p"))
    }
}
