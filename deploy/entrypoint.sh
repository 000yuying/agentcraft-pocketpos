#!/bin/sh
set -eu
: "${APP_KEY:?請在 deploy/.env 設定 APP_KEY}"
: "${APP_URL:?請在 deploy/.env 設定 APP_URL}"
case "$APP_URL" in
  https://*) ;;
  *) echo '正式 APP_URL 必須使用 HTTPS' >&2; exit 1 ;;
esac
exec pocketpos "$@"
