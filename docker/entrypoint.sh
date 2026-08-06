#!/bin/bash
set -e

Xvfb :1 -screen 0 "$NYXEDIT_RES" -nolisten tcp &
XVFB_PID=$!

fluxbox &
sleep 1

nyxedit &

# Wait for the window, then maximize it so it fills the virtual screen
for i in $(seq 1 20); do
  if DISPLAY=:1 wmctrl -r "NyxEdit" -b add,maximized_vert,maximized_horz 2>/dev/null; then
    break
  fi
  sleep 1
done

sleep 2

if [ -n "$NOVNC_PASSWORD" ]; then
  x11vnc -display :1 -forever -shared -bg -rfbport 5900 -passwd "$NOVNC_PASSWORD"
else
  x11vnc -display :1 -forever -shared -bg -rfbport 5900 -nopw
fi

mkdir -p /tmp/novnc-web
cp -r /usr/share/novnc/* /tmp/novnc-web/
cp /index.html /tmp/novnc-web/index.html

websockify --web=/tmp/novnc-web --wrap-mode=ignore 0.0.0.0:6080 localhost:5900 &
NOVNC_PID=$!

cleanup() {
  kill "$NOVNC_PID" 2>/dev/null || true
  pkill nyxedit 2>/dev/null || true
  kill "$XVFB_PID" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

wait
