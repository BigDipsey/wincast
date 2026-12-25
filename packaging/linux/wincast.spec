%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none

Name: wincast
Version: %{version}
Release: 1
Summary: Fast launcher for your desktop
License: AGPL-3.0-only
URL: https://github.com/BigDipsey/wincast
Requires: fontconfig
Recommends: libglvnd-egl
Recommends: vulkan-loader
Recommends: xdg-utils
Suggests: ddcutil
Suggests: playerctl
Suggests: poppler-utils

%description
Start apps, find files, calculate, search the web and control your
computer from one search field.

%install
cp -a %{tree}/. %{buildroot}

%files
/usr/bin/wincast
/usr/share/applications/wincast.desktop
/usr/share/icons/hicolor/scalable/apps/wincast.svg
%dir /usr/share/doc/wincast
%license /usr/share/doc/wincast/copyright
%doc /usr/share/doc/wincast/NOTICE.md
