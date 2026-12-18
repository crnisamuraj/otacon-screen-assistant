# Development

Use `Cargo.lock` and verify changes with `make check`. The local test server should reproduce the order and shape of real App Server messages. When changing the protocol, generate the schema from the version under test with `codex app-server generate-json-schema --experimental --out <temporary-directory>`.

Test changes to the desktop adapter with an invalid link, manual chat selection, and a successful launch using the test launcher. For a test with a signed-in account, use a new test chat and a synthetic image. Report whether a test used substitute processes, a live backend, or a physical desktop session.
