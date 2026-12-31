#!/bin/sh
# PR の Linux 検査。公開用ビルド、署名、端末やブラウザの起動は行わない。
set -eu
cd "$(dirname "$0")/.."
. ./scripts/lib/checks.sh

check_scripts
check_sdk_and_web
check_compiler
check_cli
finish_checks
