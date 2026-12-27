// Tests for starting, watching and stopping the realm, against a fake helper on loopback TCP.
package io.github.enclaveml.realm

import com.fasterxml.jackson.dataformat.cbor.databind.CBORMapper
import java.io.DataInputStream
import java.io.DataOutputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class RealmHostTest {
    /** Plays the helper, and the payload behind `connect`. */
    private class FakeHelper : AutoCloseable {
        private val server = ServerSocket(0, 50, InetAddress.getByName("127.0.0.1"))
        private val cbor = CBORMapper()
        val port: Int = server.localPort
        val requests = CopyOnWriteArrayList<String>()

        @Volatile
        var running = false

        @Volatile
        var unavailable: String? = null

        init {
            thread(isDaemon = true) {
                runCatching {
                    while (true) {
                        val socket = server.accept()
                        thread(isDaemon = true) { runCatching { serve(socket) } }
                    }
                }
            }
        }

        private fun serve(socket: Socket) = socket.use {
            val input = DataInputStream(it.getInputStream())
            val output = DataOutputStream(it.getOutputStream())
            while (true) {
                val type = cbor.readTree(ByteArray(input.readInt()).also(input::readFully))["type"].asText()
                requests += type
                if (type == "start") running = true
                if (type == "stop") running = false
                val reply = mapOf("type" to "ok", "running" to running, "unavailable" to unavailable)
                val body = cbor.writeValueAsBytes(reply)
                output.writeInt(body.size)
                output.write(body)
            }
        }

        override fun close() = server.close()
    }

    private val helper = FakeHelper()
    private val reasons = LinkedBlockingQueue<String>()
    private val config = PrivateModelConfig(serverUrl = "https://unused", helperPort = helper.port, log = {})
    private val host = RealmHost(config) { reasons.put(it) }

    @After
    fun close() = helper.close()

    @Test
    fun startsTheRealmAndReportsItsEnd() {
        host.start()
        assertTrue(host.isRunning)
        assertTrue(helper.requests.containsAll(listOf("start", "connect", "ready")))

        helper.running = false
        assertEquals("The realm stopped", reasons.poll(5, TimeUnit.SECONDS))
        assertFalse(host.isRunning)
    }

    @Test
    fun joinsARunningRealmAndStopsIt() {
        helper.running = true
        host.start()
        assertFalse("start" in helper.requests)

        host.stop()
        assertTrue("stop" in helper.requests)
        // The app stopped it, so its end is not reported.
        assertNull(reasons.poll(1500, TimeUnit.MILLISECONDS))
    }

    @Test
    fun saysWhyNoRealmCanRun() {
        helper.unavailable = "No Image in /data"
        assertEquals("No Image in /data", RealmHost.unavailableReason(config))
        assertThrows(IllegalStateException::class.java) { host.start() }

        helper.close()
        assertTrue(RealmHost.unavailableReason(config)!!.contains("start-helper.sh"))
    }
}
