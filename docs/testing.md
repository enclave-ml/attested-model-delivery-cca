# Tests

None of these need a phone. Run them from the repository root. You need Python
3.10 or later and Rust.

Formats, in Rust and Python:

```bash
(cd protocol/rust && cargo test)
(cd protocol/python && pip install -e ".[test]" && pytest)
```

Realm payload. It uses Linux system calls, so run its tests on Linux:

```bash
(cd vm && CARGO_BUILD_TARGET=$(rustc --print host-tuple) cargo test)
```

On a Mac, run them in Docker:

```bash
docker run --rm -v "$PWD:/src" -w /src/vm -e CARGO_TARGET_DIR=/tmp/target rust:1 sh -c 'CARGO_BUILD_TARGET=$(rustc --print host-tuple) cargo test'
```

Helper, also on Linux:

```bash
(cd helper && CARGO_BUILD_TARGET=$(rustc --print host-tuple) cargo test)
```

Server:

```bash
pip install ./protocol/python -e "./server[test]"
(cd server && pytest)
```

Android library and demo app, in the builder image:

```bash
(cd demo && ../builder/build.sh ./gradlew :realm:testDebugUnitTest :app:assembleDebug)
```

Verifier:

```bash
(cd server/cca-attestation && python -m pytest && python -m examples.verify_sample)
```
