#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
javac --release 8 -d "$tmp" UpdatePolicy.java UpdatePolicyTest.java
java -cp "$tmp" io.kestrel.companion.UpdatePolicyTest
