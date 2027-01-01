#!/bin/sh
# Lets the person at this computer open the mouse without sudo. Run with sudo, then replug the mouse.
# To undo: sudo rm /etc/udev/rules.d/70-m602.rules
set -eu
echo 'KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="04d9", ATTRS{idProduct}=="fc38", TAG+="uaccess"' \
  > /etc/udev/rules.d/70-m602.rules
udevadm control --reload
echo "Done: unplug the mouse and plug it back in. / Pronto: desplugue e plugue o mouse."
