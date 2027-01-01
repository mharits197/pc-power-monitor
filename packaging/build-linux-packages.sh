#!/bin/sh
# Build the Linux packages (.deb, .rpm, .pkg.tar.zst) from a release binary.
#
#   ./packaging/build-linux-packages.sh            # cargo build --release, then package
#   SKIP_BUILD=1 ./packaging/build-linux-packages.sh
#
# Tools needed per format: dpkg-deb (.deb), rpmbuild (.rpm), tar+zstd+python3
# (.pkg.tar.zst). A format whose tool is missing is skipped with a warning,
# so the script still produces the other two.
set -eu
umask 022

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

version="$(grep -m1 '^version = ' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')"
pkgrel="${PKGREL:-1}"
arch="$(uname -m)"
case "$arch" in
  x86_64) deb_arch=amd64 ;;
  aarch64) deb_arch=arm64 ;;
  *) deb_arch="$arch" ;;
esac

if [ "${SKIP_BUILD:-0}" != "1" ]; then
  cargo build --release
fi
bin="target/release/pc-power-monitor"
[ -x "$bin" ] || { echo "binary tidak ditemukan: $bin" >&2; exit 1; }

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
tree="$stage/tree"
mkdir -p "$tree/usr/bin" \
  "$tree/usr/share/applications" \
  "$tree/usr/share/icons/hicolor/256x256/apps" \
  "$tree/usr/share/licenses/pc-power-monitor" \
  "$tree/usr/share/doc/pc-power-monitor"
install -m755 "$bin" "$tree/usr/bin/pc-power-monitor"
install -m644 packaging/linux/pc-power-monitor.desktop \
  "$tree/usr/share/applications/pc-power-monitor.desktop"
install -m644 assets/icons/icon.png \
  "$tree/usr/share/icons/hicolor/256x256/apps/pc-power-monitor.png"
install -m644 LICENSE "$tree/usr/share/licenses/pc-power-monitor/LICENSE"
install -m644 docs/linux.md "$tree/usr/share/doc/pc-power-monitor/README-linux.md"

mkdir -p dist
desc="Pantau daya PC realtime (CPU/GPU) dan perkiraan biaya listrik PLN dalam Rupiah"
long_desc="PC Power Monitor membaca daya CPU (RAPL/hwmon) dan GPU (NVIDIA/AMD), menambahkan baseline komponen lain, lalu mengubahnya menjadi kWh dan Rupiah berdasarkan tarif PLN. Grafik 24 jam dan 7 hari, riwayat harian 90 hari, tray, dan autostart. Seluruh data tersimpan lokal di ~/.local/share/pc-power-monitor."

# Binary is built against glibc 2.39 (Ubuntu 24.04); older glibc cannot run it,
# so the .deb/.rpm declare that floor explicitly.
# Runtime libraries actually linked by the binary (checked with ldd):
# libc, libgcc, libm. libxkbcommon (+ -x11) is dlopen'ed by winit and the app
# panics without it, so it is a hard depend. Wayland/Vulkan are dlopen'ed by winit/wgpu
# at runtime, so they are recommendations/optdepends, not hard depends.

# ---------------------------------------------------------------- .deb
if command -v dpkg-deb >/dev/null 2>&1; then
  deb="$stage/deb"
  cp -a "$tree" "$deb"
  mkdir -p "$deb/DEBIAN"
  installed_kb="$(du -sk "$tree" | cut -f1)"
  cat > "$deb/DEBIAN/control" <<EOF
Package: pc-power-monitor
Version: $version-$pkgrel
Section: utils
Priority: optional
Architecture: $deb_arch
Maintainer: mharits197 <mharits197@users.noreply.github.com>
Installed-Size: $installed_kb
Depends: libc6 (>= 2.39), libgcc-s1, libxkbcommon0, libxkbcommon-x11-0
Recommends: libwayland-client0, libvulkan1, polkitd | policykit-1
Suggests: nvidia-utils
Homepage: https://github.com/mharits197/pc-power-monitor
Description: $desc
 $long_desc
EOF
  out="dist/pc-power-monitor_${version}-${pkgrel}_${deb_arch}.deb"
  dpkg-deb --root-owner-group --build "$deb" "$out" >/dev/null
  echo "$out"
else
  echo "lewati .deb: dpkg-deb tidak ditemukan" >&2
fi

# ---------------------------------------------------------------- .rpm
if command -v rpmbuild >/dev/null 2>&1; then
  rpmtop="$stage/rpm"
  mkdir -p "$rpmtop/BUILD" "$rpmtop/RPMS" "$rpmtop/SOURCES" "$rpmtop/SPECS" "$rpmtop/SRPMS"
  cat > "$rpmtop/SPECS/pc-power-monitor.spec" <<EOF
%define debug_package %{nil}
%define _build_id_links none
Name:           pc-power-monitor
Version:        $version
Release:        $pkgrel%{?dist}
Summary:        $desc
License:        MIT
URL:            https://github.com/mharits197/pc-power-monitor
BuildArch:      $arch
AutoReqProv:    no
Requires:       glibc >= 2.39, libgcc, libxkbcommon, libxkbcommon-x11
Recommends:     wayland-libs, vulkan-loader, polkit

%description
$long_desc

%install
mkdir -p %{buildroot}
cp -a $tree/. %{buildroot}/

%files
/usr/bin/pc-power-monitor
/usr/share/applications/pc-power-monitor.desktop
/usr/share/icons/hicolor/256x256/apps/pc-power-monitor.png
/usr/share/licenses/pc-power-monitor/LICENSE
/usr/share/doc/pc-power-monitor/README-linux.md

%changelog
* $(LC_ALL=C date '+%a %b %d %Y') mharits197 <mharits197@users.noreply.github.com> - $version-$pkgrel
- Paket Linux pc-power-monitor
EOF
  rpmbuild -bb --define "_topdir $rpmtop" "$rpmtop/SPECS/pc-power-monitor.spec" >/dev/null
  built="$(find "$rpmtop/RPMS" -name '*.rpm' | head -1)"
  out="dist/$(basename "$built")"
  cp "$built" "$out"
  echo "$out"
else
  echo "lewati .rpm: rpmbuild tidak ditemukan (pasang paket rpm)" >&2
fi

# ---------------------------------------------------------------- .pkg.tar.zst (Arch)
if command -v zstd >/dev/null 2>&1 && command -v python3 >/dev/null 2>&1; then
  arch_stage="$stage/arch"
  cp -a "$tree" "$arch_stage"
  size="$(du -sb "$tree" | cut -f1)"
  cat > "$arch_stage/.PKGINFO" <<EOF
pkgname = pc-power-monitor
pkgbase = pc-power-monitor
pkgver = $version-$pkgrel
pkgdesc = $desc
url = https://github.com/mharits197/pc-power-monitor
builddate = $(date +%s)
packager = mharits197
size = $size
arch = $arch
license = MIT
depend = glibc
depend = gcc-libs
depend = libxkbcommon
depend = libxkbcommon-x11
optdepend = wayland: sesi Wayland
optdepend = vulkan-icd-loader: renderer GPU
optdepend = vulkan-driver: driver Vulkan (atau mesa lavapipe)
optdepend = polkit: tombol IZINKAN SENSOR (izin baca RAPL)
optdepend = nvidia-utils: daya GPU NVIDIA lewat nvidia-smi
EOF
  python3 - "$arch_stage" <<'PY'
import hashlib, pathlib, sys
stage = pathlib.Path(sys.argv[1])
lines = ["#mtree"]
for path in sorted(stage.rglob("*")):
    rel = "./" + str(path.relative_to(stage))
    st = path.lstat()
    if path.is_dir():
        lines.append(f"{rel} time={int(st.st_mtime)}.0 type=dir uid=0 gid=0 mode={oct(st.st_mode)[-3:]}")
    elif path.is_file() and rel != "./.MTREE":
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{rel} time={int(st.st_mtime)}.0 type=file uid=0 gid=0 mode={oct(st.st_mode)[-3:]} size={st.st_size} sha256digest={digest}")
(stage / ".MTREE").write_text("\n".join(lines) + "\n")
PY
  out="dist/pc-power-monitor-$version-$pkgrel-$arch.pkg.tar.zst"
  tar --sort=name --owner=0 --group=0 --numeric-owner -cf - -C "$arch_stage" .PKGINFO .MTREE usr \
    | zstd -q -f -19 -o "$out"
  echo "$out"
else
  echo "lewati .pkg.tar.zst: zstd atau python3 tidak ditemukan" >&2
fi
