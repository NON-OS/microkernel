#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The CI gate on this machine, in one command: nonos-ci/local-checks.sh against
# the base, then every Linux job of ci.yml, verify.yml, long.yml, lean.yml and
# nox-vyper.yml as nonos-ci/ci-local.py reads them from the workflow files.
# Arguments go to ci-local.py: a selection such as `ci:lint-switches` or
# `verify`, --list, --with-installs. Both halves always run; it fails if either does.
#
#   nonos-ci/ci-local.sh [ci-local.py arguments]
#   NONOS_CI_BASE=origin/main nonos-ci/ci-local.sh   (the local-checks base)
set -uo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$here/.."
case " $* " in
*" --list "*) exec python3 "$here/ci-local.py" "$@" ;;
esac
bash "$here/local-checks.sh" "${NONOS_CI_BASE:-origin/main}"
pre=$?
python3 "$here/ci-local.py" "$@"
jobs=$?
[ "$pre" -eq 0 ] && [ "$jobs" -eq 0 ]
