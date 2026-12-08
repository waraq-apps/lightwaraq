# shellcheck shell=bash
# Font setup for local packaging; sourced after packaging/env.sh.
prepare_fonts() {
  local font_dir="${EXTRA_FONTS_DIR:-$ROOT/../extra-fonts}"
  # Relative overrides are documented relative to the workspace, regardless of the caller's cwd.
  case "$font_dir" in
    /*) ;;
    *) font_dir="$ROOT/$font_dir" ;;
  esac

  if [[ -z "${EXTRA_FONTS_DIR:-}" ]] && [[ ! -e "$font_dir" ]]; then
    # Same revision as release.yml. Never update or reset an existing checkout.
    local revision=b076417b5880bd4154bd22f00695b1d28c6bea83
    echo "==> downloading extra-fonts ($revision) to $font_dir"
    if ! git clone --no-checkout https://github.com/storytold/craft-fonts "$font_dir" ||
       ! git -C "$font_dir" checkout --detach "$revision"; then
      echo "error: could not prepare extra-fonts; provide a complete checkout with EXTRA_FONTS_DIR" >&2
      return 1
    fi
  fi

  if [[ ! -f "$font_dir/fonts/manifest.txt" ]]; then
    echo "error: missing $font_dir/fonts/manifest.txt; set EXTRA_FONTS_DIR to a complete extra-fonts checkout" >&2
    return 1
  fi
  EXTRA_FONTS_DIR="$(cd "$font_dir" && pwd)" || return 1
  export EXTRA_FONTS_DIR
  # Fail the build if required faces are missing, rather than ship empty glyph boxes.
  export EXTRA_FONTS_REQUIRED=1
  echo "==> embedding fonts from $EXTRA_FONTS_DIR"
}
