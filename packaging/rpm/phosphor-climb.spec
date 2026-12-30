# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
#
# RPM for RHEL 10 / Rocky 10 / AlmaLinux 10. Built offline from the vendored
# tarball, which carries this spec:
#   rpmbuild -ta phosphor-climb-0.1.0-vendored.tar.gz
%global debug_package %{nil}
%global app_id io.github.the_cate_tech.PhosphorClimb

Name:           phosphor-climb
Version:        0.1.0
Release:        1%{?dist}
Summary:        A game for getting certified, with drills that are really checked
# The program also contains Rust crates under these licences; see THIRD-PARTY.md.
License:        GPL-3.0-or-later AND MIT AND (MIT OR Apache-2.0) AND (Unlicense OR MIT) AND Unicode-3.0
URL:            https://github.com/The-Cate-Tech/phosphor-climb
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}-vendored.tar.gz

BuildRequires:  rust >= 1.92
BuildRequires:  cargo
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  pkgconfig(gtk4) >= 4.14
BuildRequires:  pkgconfig(libadwaita-1) >= 1.5
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib

Requires:       hicolor-icon-theme
Requires:       gtk4 >= 4.14
Requires:       libadwaita >= 1.5
# GTK stops at start without it and doesn't ask for it.
Requires:       libglvnd-gles
# Drills are checked over SSH.
Requires:       openssh-clients
Recommends:     phosphor-date

%description
Red Hat's certifications as a mountain, from a first terminal to Red Hat
Certified Architect. Steps earn XP, ranks and badges, weekly streaks forgive a
missed week, and you set the rewards. Drills are checked on a practice VM over
SSH, and boss fights are timed mock exams. Due dates go to Phosphor Date. No
account, no telemetry. Not affiliated with Red Hat.

%prep
%autosetup

%build
make CARGO_FLAGS="--frozen --offline"

%install
%make_install PREFIX=%{_prefix}

%check
cargo test --release --frozen --offline
%{buildroot}%{_bindir}/phosphor-climb --selftest
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
appstream-util validate-relax --nonet %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml

%files
%license LICENSE THIRD-PARTY.md TRADEMARKS.md
%doc README.md CHANGELOG.md DECISIONS.md PRIVACY.md
%{_bindir}/phosphor-climb
%{_datadir}/applications/%{app_id}.desktop
%{_metainfodir}/%{app_id}.metainfo.xml
%{_datadir}/icons/hicolor/*/apps/%{app_id}.*

%changelog
* Wed Dec 30 2026 Dennis Walter Godowsky - 0.1.0-1
- First version
