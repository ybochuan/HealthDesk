#!/usr/bin/env bash
# Read-only hints for a Linux checkout. No wrapper bootstrapping, SDK manager or device calls.
set -eu
cd "$(dirname "$0")/../../.."
java -version
for cmd in javac gradle adb; do command -v "$cmd" || echo "$cmd missing on PATH"; done
for key in JAVA_HOME ANDROID_HOME ANDROID_SDK_ROOT GRADLE_USER_HOME; do
    if [[ -z "${!key:-}" ]]; then echo "$key unset"; else echo "$key set"; fi
done
gradle_home=${GRADLE_USER_HOME:-$HOME/.gradle}
sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
check_file() { if [[ -e "$2" ]]; then echo "$1 present"; else echo "$1 absent"; fi; }
check_file local.properties mobile/android/local.properties
check_file android-36 "$sdk/platforms/android-36/android.jar"
check_file build-tools-36.0.0 "$sdk/build-tools/36.0.0/aapt2"
check_file gradle-8.11.1 "$gradle_home/wrapper/dists/gradle-8.11.1-bin"
check_file dependencies "$gradle_home/caches/modules-2/files-2.1"
check_file wrapper mobile/android/gradle/wrapper/gradle-wrapper.jar
echo 'Presence is not readiness. No builds attempted.'
