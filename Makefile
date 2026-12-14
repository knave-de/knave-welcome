PREFIX ?= /usr/local
SYSCONFDIR ?= /etc
APP_ID := de.knave.Welcome

.PHONY: build install uninstall
build:
	cargo build --release --locked

install: build
	install -Dm755 target/release/knave-welcome "$(DESTDIR)$(PREFIX)/bin/knave-welcome"
	install -Dm644 "data/$(APP_ID).desktop" "$(DESTDIR)$(PREFIX)/share/applications/$(APP_ID).desktop"
	install -Dm644 data/icons/knave-logo-dark.svg "$(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(APP_ID).svg"
	install -Dm644 "data/autostart/$(APP_ID).desktop" "$(DESTDIR)$(SYSCONFDIR)/xdg/autostart/$(APP_ID).desktop"

uninstall:
	rm -f "$(DESTDIR)$(PREFIX)/bin/knave-welcome"
	rm -f "$(DESTDIR)$(PREFIX)/share/applications/$(APP_ID).desktop"
	rm -f "$(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(APP_ID).svg"
	rm -f "$(DESTDIR)$(SYSCONFDIR)/xdg/autostart/$(APP_ID).desktop"
