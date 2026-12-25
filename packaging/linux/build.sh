#!/bin/sh
set -eu

cd "$(dirname "$0")/../.."
here=packaging/linux
program=${1:-target/release/wincast}
output=${2:-target}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
chmod 755 "$work"
umask 022

tree=$work/tree
install -Dm755 "$program" "$tree/usr/bin/wincast"
install -Dm644 "$here/wincast.desktop" "$tree/usr/share/applications/wincast.desktop"
install -Dm644 packaging/wincast.svg "$tree/usr/share/icons/hicolor/scalable/apps/wincast.svg"
install -Dm644 LICENSE "$tree/usr/share/doc/wincast/copyright"
install -Dm644 NOTICE.md "$tree/usr/share/doc/wincast/NOTICE.md"

rpmbuild -bb --quiet --target x86_64 --define "_topdir $work/rpm" --define "version $version" \
    --define "tree $tree" "$here/wincast.spec"
mv "$work"/rpm/RPMS/x86_64/*.rpm "$output/wincast-linux-x64.rpm"

size=$(du -sk "$tree" | cut -f 1)
mkdir "$tree/DEBIAN"
sed "s/@VERSION@/$version/; s/@SIZE@/$size/" "$here/control" > "$tree/DEBIAN/control"
dpkg-deb --root-owner-group --build "$tree" "$output/wincast-linux-x64.deb"

archive=$work/wincast
install -Dm755 "$program" "$archive/wincast"
install -Dm755 "$here/install.sh" "$archive/install.sh"
cp "$here/wincast.desktop" packaging/wincast.svg LICENSE NOTICE.md README.md "$archive"
tar -czf "$output/wincast-linux-x64.tar.gz" -C "$work" --owner=0 --group=0 wincast
