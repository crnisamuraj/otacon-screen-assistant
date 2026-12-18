target_dir = $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)

PREFIX ?= /usr
BINARY ?= build/otacon-screen-assistant
app_id = io.otacon.ScreenAssistant

.PHONY: all check install launcher
all:
	cargo build --release --locked
	install -Dm755 "$(target_dir)/release/otacon-screen-assistant" build/otacon-screen-assistant

check:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked

install:
	install -Dm755 "$(BINARY)" "$(DESTDIR)$(PREFIX)/bin/otacon-screen-assistant"
	install -Dm644 "packaging/$(app_id).desktop" "$(DESTDIR)$(PREFIX)/share/applications/$(app_id).desktop"
	install -Dm644 "packaging/$(app_id).svg" "$(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(app_id).svg"
	install -Dm644 "packaging/$(app_id).metainfo.xml" "$(DESTDIR)$(PREFIX)/share/metainfo/$(app_id).metainfo.xml"

launcher: all
	python3 packaging/install-launcher.py
