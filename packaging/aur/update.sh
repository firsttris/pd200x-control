#!/bin/sh
# Sets PKGBUILD and .SRCINFO to a release, with the checksums published in it:
#
#   packaging/aur/update.sh 0.1.18
#
# .SRCINFO is written here instead of with `makepkg --printsrcinfo`, so this works without Arch.
set -eu
cd "$(dirname "$0")"
version=${1:?usage: update.sh <version>}
sums=$(curl -fsSL "https://github.com/firsttris/pd200x-control/releases/download/v$version/SHA256SUMS")
sum() {
  printf '%s\n' "$sums" | awk -v file="$1" '$2 == file || $2 == "*" file { print $1; found = 1 } END { exit !found }'
}
deb=$(sum "pd200x-control_${version}_amd64.deb")
cli=$(sum "pd200x-cli-$version-x86_64-linux.tar.gz")

sed -E -e "s/^pkgver=.*/pkgver=$version/" -e 's/^pkgrel=.*/pkgrel=1/' \
  -e "/^sha256sums=/,/\)\$/c\\
sha256sums=('$deb'\\
            '$cli')" PKGBUILD > PKGBUILD.new
mv PKGBUILD.new PKGBUILD

bash -c '
  set -eu
  . ./PKGBUILD
  field() { local name=$1 value; shift; for value; do printf "\t%s = %s\n" "$name" "$value"; done; }
  printf "pkgbase = %s\n" "$pkgname"
  field pkgdesc "$pkgdesc"
  field pkgver "$pkgver"
  field pkgrel "$pkgrel"
  field url "$url"
  for name in arch license depends optdepends provides conflicts options source sha256sums; do
    declare -n values=$name
    field "$name" "${values[@]}"
  done
  printf "\npkgname = %s\n" "$pkgname"
' > .SRCINFO
