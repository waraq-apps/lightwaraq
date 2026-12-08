#!/usr/bin/env bash
# Stage the LightWaraq Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.lightwaraq-nightly"
mv "$stage/bin/lightwaraq" "$stage/bin/.lightwaraq-nightly/lightwaraq"
mv "$stage/bin/lightwaraq-cli" "$stage/bin/.lightwaraq-nightly/lightwaraq-cli"
cp "$here/nightly-arch-launch.sh" "$stage/bin/lightwaraq"
cp "$here/nightly-arch-launch.sh" "$stage/bin/lightwaraq-cli"
chmod 755 "$stage/bin/lightwaraq" "$stage/bin/lightwaraq-cli"

# The packager installs this tree as it is, so the Nightly desktop entry, metainfo and icon are
# named for the Nightly channel here: leaving the stable ids would make them rename three files
# and would collide with a stable install's menu entry.
app_id=com.waraqapps.lightwaraq
nightly_id="$app_id.nightly-v1"
if [ -f "$stage/share/applications/$app_id.desktop" ]; then
  # The packager renames the launchers to lightwaraq-nightly(-cli) when it installs this tree, so the
  # menu entry must name the installed command: `Exec=lightwaraq` would start stable beside it.
  sed -e 's#^Exec=lightwaraq\([[:space:]]\|$\)#Exec=lightwaraq-nightly\1#' \
      -e 's#^TryExec=lightwaraq$#TryExec=lightwaraq-nightly#' \
      -e "s|^Icon=$app_id$|Icon=$nightly_id|" \
      -e "s|^StartupWMClass=.*|StartupWMClass=$nightly_id|" \
      -e "s|^Name=LightWaraq$|Name=LightWaraq Nightly|" \
      -e '/^MimeType=/d' \
      "$stage/share/applications/$app_id.desktop" >"$stage/share/applications/$nightly_id.desktop"
  rm -f "$stage/share/applications/$app_id.desktop"
fi
if [ -f "$stage/share/metainfo/$app_id.metainfo.xml" ]; then
  sed -e "s|<id>$app_id</id>|<id>$nightly_id</id>|g" \
      -e "s|<name>LightWaraq</name>|<name>LightWaraq Nightly</name>|g" \
      -e "s|<launchable type=\"desktop-id\">$app_id.desktop</launchable>|<launchable type=\"desktop-id\">$nightly_id.desktop</launchable>|g" \
      -e "s|<icon type=\"stock\">$app_id</icon>|<icon type=\"stock\">$nightly_id</icon>|g" \
      -e "s|<binary>lightwaraq</binary>|<binary>lightwaraq-nightly</binary>|g" \
      "$stage/share/metainfo/$app_id.metainfo.xml" >"$stage/share/metainfo/$nightly_id.metainfo.xml"
  rm -f "$stage/share/metainfo/$app_id.metainfo.xml"
fi
if [ -d "$stage/share/icons/hicolor" ]; then
  nightly_icon="$here/../../assets/app-icon/lightwaraq-nightly.png"
  if [ -f "$nightly_icon" ]; then
    rm -rf "$stage/share/icons/hicolor"
    install -Dm644 "$nightly_icon" "$stage/share/icons/hicolor/256x256/apps/$nightly_id.png"
  fi
fi
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
