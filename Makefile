# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
#   make                  build
#   make test             the rules
#   make selftest         does this copy work?
#   sudo make install     install (the RPM uses this too)
#   sudo make uninstall

PREFIX  ?= /usr
ID      := io.github.the_cate_tech.PhosphorClimb
SIZES   := 16 24 32 48 64 128 256 512
CARGO_FLAGS ?= --locked

.PHONY: all test selftest licenses install uninstall tarballs clean

all:
	cargo build --release $(CARGO_FLAGS)

test:
	cargo test $(CARGO_FLAGS)

selftest: all
	target/release/phosphor-climb --selftest

licenses:
	bash build-aux/gen-third-party.sh

install:
	install -Dm755 target/release/phosphor-climb $(DESTDIR)$(PREFIX)/bin/phosphor-climb
	install -Dm644 data/$(ID).desktop $(DESTDIR)$(PREFIX)/share/applications/$(ID).desktop
	install -Dm644 data/phosphor-climb.tools.json $(DESTDIR)/usr/share/phosphor/tools/phosphor-climb.json
	install -Dm644 docs/guide.md $(DESTDIR)/usr/share/phosphor/guides/phosphor-climb.md
	install -Dm644 data/$(ID).metainfo.xml $(DESTDIR)$(PREFIX)/share/metainfo/$(ID).metainfo.xml
	install -Dm644 data/icons/hicolor/scalable/apps/$(ID).svg $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(ID).svg
	for z in $(SIZES); do \
		install -Dm644 data/icons/hicolor/$${z}x$${z}/apps/$(ID).png \
			$(DESTDIR)$(PREFIX)/share/icons/hicolor/$${z}x$${z}/apps/$(ID).png; \
	done

uninstall:
	rm -f $(DESTDIR)/usr/share/phosphor/tools/phosphor-climb.json $(DESTDIR)/usr/share/phosphor/guides/phosphor-climb.md
	rm -f $(DESTDIR)$(PREFIX)/bin/phosphor-climb $(DESTDIR)$(PREFIX)/share/applications/$(ID).desktop \
	      $(DESTDIR)$(PREFIX)/share/metainfo/$(ID).metainfo.xml $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(ID).svg
	for z in $(SIZES); do rm -f $(DESTDIR)$(PREFIX)/share/icons/hicolor/$${z}x$${z}/apps/$(ID).png; done

tarballs:
	bash build-aux/make-tarballs.sh

clean:
	cargo clean
