// Starts, watches and stops the realm that runs the payload, through the root helper.
package io.github.enclaveml.realm

import java.util.concurrent.Executors

/** Blocking realm lifecycle. [onStopped] is called when a running realm stops on its own. */
internal class RealmHost(
    private val config: PrivateModelConfig,
    private val onStopped: (reason: String) -> Unit,
) {
    /** Identifies one run, so that the end of an earlier one is not taken for this one's. */
    private class Run

    @Volatile
    private var run: Run? = null

    val isRunning: Boolean get() = run != null

    /** Starts the realm, or joins one that is already running, and waits until the payload answers. */
    fun start() {
        if (isRunning) return
        unavailableReason(config)?.let { error(it) }
        HelperClient.use(config.helperPort) { helper ->
            if (helper.status().running) {
                config.log("Joined the running realm")
            } else {
                helper.start(config.memoryBytes, config.cpus)
                config.log("Started the realm")
            }
        }
        val started = Run()
        run = started
        executor.execute { watch(started) }
        try {
            waitUntilReady(started)
        } catch (e: Exception) {
            // Otherwise the next start would see it running and skip waitUntilReady.
            runCatching { stop() }
            throw e
        }
        config.log("The realm is running and the payload is ready")
    }

    /** Stops the realm, also one that an earlier process of this app started. */
    fun stop() {
        run = null
        HelperClient.use(config.helperPort) { it.stop() }
    }

    /** Stops the realm without waiting, if it is running. */
    fun stopLater() {
        if (!isRunning) return
        run = null
        executor.execute { runCatching { HelperClient.use(config.helperPort) { it.stop() } } }
    }

    /** Polls the payload until it answers, for up to 60 seconds. */
    private fun waitUntilReady(started: Run) {
        repeat(120) {
            check(run === started) { "The realm stopped while starting" }
            if (runCatching { PayloadClient.use(config.helperPort) { it.ready() } }.isSuccess) return
            Thread.sleep(500)
        }
        error("The payload did not answer within 60 seconds")
    }

    /** Asks the helper every second whether the realm still runs, and reports when it does not. */
    private fun watch(started: Run) {
        while (run === started) {
            val reason = runCatching { HelperClient.use(config.helperPort) { it.status() } }
                .fold({ if (it.running) null else "The realm stopped" }, { "Lost the realm helper: ${it.message}" })
            // Ignore a realm this host already stopped or replaced.
            if (reason != null && run === started) {
                run = null
                config.log(reason)
                onStopped(reason)
            }
            Thread.sleep(1_000)
        }
    }

    companion object {
        /** Watches realms for every host. Idle threads end after a minute. */
        private val executor = Executors.newCachedThreadPool()

        /** Why no realm can run here, or null if one can. Blocks: call it on a background thread. */
        fun unavailableReason(config: PrivateModelConfig): String? =
            runCatching { HelperClient.use(config.helperPort) { it.status() } }
                .fold({ it.unavailable }, { it.message ?: "The realm helper does not answer" })
    }
}
