// Settings for a PrivateModel.
package io.github.enclaveml.realm

import android.util.Log

data class PrivateModelConfig(
    /** The model delivery server, for example `https://127.0.0.1:8443`. */
    val serverUrl: String,
    /** Asset holding the CA certificate the server's TLS certificate must chain to. Null trusts the system CAs. */
    val serverCaAsset: String? = null,
    /** Loopback port of the root helper that starts the realm. */
    val helperPort: Int = 5100,
    /**
     * Memory of the realm. It holds the decrypted model twice while loading it. Like [cpus], it is
     * measured: the server must approve the realm again after a change.
     */
    val memoryBytes: Long = 3L * 1024 * 1024 * 1024,
    val cpus: Int = 4,
    /** Receives progress messages. Called from background threads. */
    val log: (String) -> Unit = { Log.i("PrivateModel", it) },
)