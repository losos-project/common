# Reboot an initrd that has not handed over to the system within
# BOOT_INITRD_TIMEOUT seconds. Time a passphrase or PIN prompt is open
# (systemd's ask-password files) does not count: a person may be typing.

limit=${BOOT_INITRD_TIMEOUT:?}
waited=0
while [ "$waited" -lt "$limit" ]; do
  sleep 5
  if ! compgen -G '/run/systemd/ask-password/ask.*' > /dev/null; then
    waited=$((waited + 5))
  fi
done
echo "The initrd ran for $limit seconds without starting the system; rebooting." > /dev/kmsg
systemctl reboot --force
