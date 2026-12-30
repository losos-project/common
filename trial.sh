
# Nothing here signs in to anything.
set +e
export LANG=sk_SK.UTF-8 PATH=$PWD/target/release:$PATH
a() { adb -s "$serial" "$@"; }
adb -s "$serial" logcat -G 16M

step "The Pixel, described"
android-app-support device | tee "$out/device.txt" | cut -c1-200

# What a started app does: its window at three moments, whether it still
# runs, and what the log says of it.
watch_app() {
  local package=$1 name=$2 pid
  a logcat -c
  android-app-support run "$package" > "$out/$name-scrcpy.log" 2>&1 &
  pid=$!
  for at in 20 45 80; do
    sleep $((at == 20 ? 20 : at == 45 ? 25 : 35))
    import -window root "$out/$name-$at.png"
    echo "$name at $at s: process $(a shell pidof "$package" | tr -d '\r')"
  done
  a shell dumpsys activity activities | grep -E "$package" | head -12 > "$out/$name-activities.txt"
  a shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1
  a logcat -d > "$out/$name-logcat.txt"
  grep -E "FATAL|AndroidRuntime|am_crash|Force finishing|has died|Displayed $package|START u0.*$package" "$out/$name-logcat.txt" | head -40 | tee "$out/$name-log.txt"
  kill "$pid"; wait "$pid" 2> /dev/null
  sleep 3
}

step "Firefox from Google Play, in its parts"
losos-catalogues install play org.mozilla.firefox | tail -3; echo "exit ${PIPESTATUS[0]}"
a shell pm path org.mozilla.firefox | tee "$out/firefox-path.txt"
watch_app org.mozilla.firefox firefox

step "George from AppGallery"
losos-catalogues install appgallery C101459073 | tail -3; echo "exit ${PIPESTATUS[0]}"
a shell dumpsys package sk.slsp.georgego | grep -E 'versionName|primaryCpuAbi|installerPackageName' | tee "$out/george-ag-package.txt"
watch_app sk.slsp.georgego george-ag

step "George from Google Play"
a uninstall sk.slsp.georgego
losos-catalogues install play sk.slsp.georgego | tail -3; echo "exit ${PIPESTATUS[0]}"
a shell dumpsys package sk.slsp.georgego | grep -E 'versionName|primaryCpuAbi|installerPackageName' | tee "$out/george-play-package.txt"
watch_app sk.slsp.georgego george-play

step "An app's page in Google Play"
losos-catalogues page play com.mojang.minecraftpe; echo "exit $?"
sleep 40; import -window root "$out/page-play.png"
systemctl --user list-units 'run-*' --no-pager | head
android-app-support open-url 'nothing-opens-this://x'; echo "exit $? (1 expected)"
android-app-support open-url "market://x';reboot'"; echo "exit $? (2 expected)"
android-app-support stop
kill "$xvfb"
